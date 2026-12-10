//! Experimental interpreter. Unsupported runtime features fail closed.
use crate::{Diagnostic,parser::Node,semantic,heap::{GraphHeap,Handle}};
use std::{collections::HashMap,io::Write};
#[derive(Clone,Debug,PartialEq)]
enum V { Int(i64), Byte(u8), Float32(f32), Float(f64), Decimal(crate::decimal::Decimal), Bool(bool), Str(String), File(crate::resource::FileHandle), Unit, None, Some(Box<V>), Ok(Box<V>), Err(Box<V>), List(Handle), Range(i64,i64,bool), Record(String, HashMap<String,V>), Enum(String,String,Vec<V>) }
// Logical owned payload only; shared handles and allocator metadata are excluded.
fn owned_bytes(v:&V)->usize{match v{V::Str(s)=>s.capacity(),V::Some(x)|V::Ok(x)|V::Err(x)=>std::mem::size_of::<V>().saturating_add(owned_bytes(x)),V::Record(n,fields)=>fields.iter().fold(n.capacity().saturating_add(fields.capacity().saturating_mul(std::mem::size_of::<(String,V)>())),|a,(k,v)|a.saturating_add(k.capacity()).saturating_add(owned_bytes(v))),V::Enum(n,k,xs)=>xs.iter().fold(n.capacity().saturating_add(k.capacity()).saturating_add(xs.capacity().saturating_mul(std::mem::size_of::<V>())),|a,v|a.saturating_add(owned_bytes(v))),_=>0}}

type R<T> = Result<T,Diagnostic>;
fn error(n:&Node,code:&'static str,message:&'static str)->Diagnostic{Diagnostic{code,start:n.start,end:n.end,message}}
struct Vm<'a,W>{ funcs:HashMap<String,&'a Node>, records:HashMap<String,&'a Node>, enums:HashMap<String,&'a Node>, frames:Vec<Vec<HashMap<String,V>>>, out:W, fuel:u64, literals:HashMap<usize,semantic::Type>, propagated:Option<V>, heap:GraphHeap<Vec<V>>, temporary:Vec<Handle>, abort_cleanup:bool, unwind_depth:usize }
pub fn run<W:Write>(bytes:&[u8],out:W)->R<()> {
 let (ast,literals)=semantic::check_typed(bytes)?;execute(ast,literals,out)
}
pub fn run_ast<W:Write>(ast:Node,out:W)->R<()>{let (ast,literals)=semantic::check_ast(ast)?;execute(ast,literals,out)}
fn execute<W:Write>(ast:Node,literals:HashMap<usize,semantic::Type>,out:W)->R<()> {
 let names:Vec<&str>=ast.children.iter().filter(|d|matches!(d.kind,"struct"|"enum")).map(|d|d.children[0].text.as_str()).chain(ast.children.iter().filter(|d|matches!(d.kind,"function"|"struct"|"enum")).flat_map(|d|d.children[1].children.iter().map(|x|x.text.as_str()))).collect();
 validate(&ast,&names)?;
 let mut vm=Vm{funcs:HashMap::new(),records:HashMap::new(),enums:HashMap::new(),frames:vec![],out,fuel:100_000,literals,propagated:None,heap:GraphHeap::with_budget(10_000,crate::resource::managed_budget()),temporary:vec![],abort_cleanup:false,unwind_depth:0};
 for d in &ast.children {if d.kind=="function"{vm.funcs.insert(d.children[0].text.clone(),d);}else if d.kind=="struct"{vm.records.insert(d.children[0].text.clone(),d);}else if d.kind=="enum"{vm.enums.insert(d.children[0].text.clone(),d);}}
 let main=vm.funcs.get("main").copied().ok_or_else(||error(&ast,"RUN001","missing main"))?;
 if !main.children[1].children.is_empty() || !main.children[2].children.is_empty() || (main.children.len()==5 && (main.children[3].children[0].text!="Unit" || main.children[3].children.last().is_some_and(|x|x.text=="?"))){return Err(error(main,"RUN001","main must have no parameters and return Unit"));}
 vm.call(main,vec![])?;Ok(())
}
impl<'a,W:Write> Vm<'a,W>{
 fn list(&self,n:&Node,h:Handle)->R<&Vec<V>>{self.heap.get_value(h).ok_or_else(||error(n,"RUN003","invalid managed list handle"))}
 fn alloc_list(&mut self,n:&Node,xs:Vec<V>)->R<V>{let mut edges=vec![];for v in &xs{roots(v,&mut edges);}let payload=xs.iter().fold(xs.capacity().saturating_mul(std::mem::size_of::<V>()),|a,v|a.saturating_add(owned_bytes(v)));if !self.heap.fits(&edges,payload){let mark=self.temporary.len();self.temporary.extend(edges.iter().copied());let result=self.collect(n);self.temporary.truncate(mark);result?;}let h=self.heap.alloc_value(edges,payload,xs).map_err(|_|error(n,"RUN004","managed heap allocation failed"))?;Ok(V::List(h))}
 fn collect(&mut self,n:&Node)->R<()> {let mut rs=self.temporary.clone();for frame in &self.frames{for scope in frame{for v in scope.values(){roots(v,&mut rs);}}}if let Some(v)=&self.propagated{roots(v,&mut rs);}self.heap.collect(&rs).map_err(|_|error(n,"RUN003","invalid GC root"))?;Ok(())}
 fn tick(&mut self,n:&Node)->R<()> {if self.fuel==0{return Err(error(n,"RUN004","execution step limit"));}self.fuel-=1;Ok(())}
 fn scopes(&mut self)->&mut Vec<HashMap<String,V>>{self.frames.last_mut().unwrap()}
 fn call(&mut self,n:&'a Node,args:Vec<V>)->R<V>{if self.frames.len()>=64{return Err(error(n,"RUN004","call depth limit"));}let mut scope=HashMap::new();for(p,v)in n.children[2].children.iter().zip(args){scope.insert(p.children[0].text.clone(),v);}self.frames.push(vec![scope]);let r=self.block(n.children.last().unwrap(),false);self.frames.pop();match r {Err(e) if e.code=="INTERNAL_PROPAGATE"=>self.propagated.take().ok_or_else(||error(n,"RUN003","missing propagated value")),Err(e)=>{self.propagated=None;Err(e)},Ok(v)=>Ok(v.unwrap_or(V::Unit))}}
 fn block(&mut self,n:&Node,nested:bool)->R<Option<V>>{if nested{self.scopes().push(HashMap::new());}let mut deferred=vec![];let mut result=Ok(None);for s in &n.children{if s.kind=="defer"{if let Err(e)=self.tick(s){result=Err(e);break;}deferred.push(&s.children[0]);continue;}match self.stmt(s){Ok(None)=>{if self.frames.len()==1 && self.frames[0].len()==1 && !nested && std::ptr::eq(n,self.funcs["main"].children.last().unwrap()){if let Err(e)=self.collect(n){result=Err(e);break;}}},r=>{result=r;break;}}}if self.unwind_depth>0 && result.as_ref().err().is_some_and(|e|matches!(e.code,"RUN002"|"RUN006")){self.abort_cleanup=true;}for d in deferred.into_iter().rev(){if self.abort_cleanup{break;}let pending=self.propagated.take();let mark=self.temporary.len();if let Some(v)=&pending{roots(v,&mut self.temporary);}let unwinding=result.as_ref().err().is_some_and(|e|matches!(e.code,"RUN002"|"RUN006"));if unwinding{self.unwind_depth+=1;}let cleanup_result=self.block(d,true);if unwinding{self.unwind_depth-=1;}if let Err(e)=cleanup_result{let double=result.as_ref().err().is_some_and(|e|e.code!="INTERNAL_PROPAGATE");self.propagated=None;result=Err(e);self.temporary.truncate(mark);if double{self.abort_cleanup=true;break;}}else{self.propagated=pending;self.temporary.truncate(mark);}}if nested{self.scopes().pop();}result}
 fn stmt(&mut self,n:&Node)->R<Option<V>>{let mark=self.temporary.len();let r=self.stmt_inner(n);self.temporary.truncate(mark);if let Ok(Some(v))=&r{roots(v,&mut self.temporary);}r}
 fn stmt_inner(&mut self,n:&Node)->R<Option<V>>{self.tick(n)?;let c=&n.children;match n.kind{
 "binding"=>{let v=self.expr(c.last().unwrap())?;self.scopes().last_mut().unwrap().insert(c[1].text.clone(),v);},
 "assignment"=>{let mut v=self.expr(&c[2])?;if c[1].text!="="{let old=self.lookup(&c[0])?;v=bin(n,&c[1].text[..1],old,v)?;}let slot=self.scopes().iter_mut().rev().find_map(|s|s.get_mut(&c[0].text)).ok_or_else(||error(n,"RUN001","unknown binding"))?;*slot=v;},
 "return"=>return Ok(Some(if c.is_empty(){V::Unit}else{self.expr(&c[0])?})),
 "if"=>{if self.expr(&c[0])?==V::Bool(true){return self.block(&c[1],true);}if c.len()==3{return if c[2].kind=="if"{self.stmt(&c[2])}else{self.block(&c[2],true)};}},
 "while"=>{while self.expr(&c[0])?==V::Bool(true){self.tick(n)?;if let Some(v)=self.block(&c[1],true)?{return Ok(Some(v));}}},
 "for"=>{let iterable=self.expr(&c[1])?;match iterable{V::List(h)=>{let xs=self.list(n,h)?.clone();for x in xs{if let Some(v)=self.iteration(n,x)?{return Ok(Some(v));}}},V::Range(mut a,b,inclusive)=>{while a<b || (inclusive&&a==b){if let Some(v)=self.iteration(n,V::Int(a))?{return Ok(Some(v));}if a==b{break;}a+=1;}},_=>return Err(error(n,"RUN003","unsupported iterable"))}},
 _=>{self.expr(n)?;}}Ok(None)}
 fn iteration(&mut self,n:&Node,v:V)->R<Option<V>>{self.tick(n)?;self.scopes().push(HashMap::from([(n.children[0].text.clone(),v)]));let r=self.block(&n.children[2],false);self.scopes().pop();r}
 fn lookup(&mut self,n:&Node)->R<V>{self.scopes().iter().rev().find_map(|s|s.get(&n.text)).cloned().ok_or_else(||error(n,"RUN001","unknown binding"))}
 fn expr(&mut self,n:&Node)->R<V>{let mark=self.temporary.len();let r=self.expr_inner(n);self.temporary.truncate(mark);if let Ok(v)=&r{roots(v,&mut self.temporary);}r}
 fn expr_inner(&mut self,n:&Node)->R<V>{self.tick(n)?;let c=&n.children;Ok(match n.kind{
 "decimal"=>V::Decimal(crate::decimal::Decimal::parse(&n.text).ok_or_else(||error(n,"RUN002","decimal range exceeded"))?),"float" if self.literals.get(&n.start)==Some(&semantic::Type::Float32)=>V::Float32(n.text.parse().map_err(|_|error(n,"RUN002","invalid float32"))?),"integer" if self.literals.get(&n.start)==Some(&semantic::Type::Byte)=>V::Byte(n.text.parse().map_err(|_|error(n,"RUN002","byte overflow"))?),"float"=>V::Float(n.text.parse::<f64>().map_err(|_|error(n,"RUN002","invalid float"))?),"integer"=>V::Int(n.text.parse().map_err(|_|error(n,"RUN002","integer overflow"))?),"string"=>{let mut s=String::new();let mut it=n.text[1..n.text.len()-1].chars();while let Some(ch)=it.next(){s.push(if ch=='\\'{match it.next(){Some('n')=>'\n',Some('r')=>'\r',Some('t')=>'\t',Some(x)=>x,None=>return Err(error(n,"RUN003","invalid escape"))}}else{ch});}V::Str(s)},
 "identifier"=>self.lookup(n)?,"token"=>match n.text.as_str(){"true"=>V::Bool(true),"false"=>V::Bool(false),"none"=>V::None,_=>return Err(error(n,"RUN003","unsupported token"))},"group"=>self.expr(&c[0])?,"list"=>{let xs=c.iter().map(|x|self.expr(x)).collect::<R<Vec<_>>>()?;self.alloc_list(n,xs)?},
 "unary"=>match(c[0].text.as_str(),self.expr(&c[1])?){("!",V::Bool(b))=>V::Bool(!b),("-",V::Decimal(d))=>V::Decimal(d.neg()),("-",V::Float32(f))=>V::Float32(-f),("-",V::Float(f))=>V::Float(-f),("-",V::Int(i))=>V::Int(i.checked_neg().ok_or_else(||error(n,"RUN002","integer overflow"))?),_=>return Err(error(n,"RUN003","unsupported unary"))},
 "binary"=>{let a=self.expr(&c[0])?;let op=c[1].text.as_str();match(op,&a){("&&",V::Bool(false))=>a,("||",V::Bool(true))=>a,("??",V::None)=>self.expr(&c[2])?,("??",V::Some(v))=>*v.clone(),("??",_)=>return Err(error(n,"RUN003","invalid optional")),_=>{let b=self.expr(&c[2])?;bin(n,op,a,b)?}}},
 "index"=>match(self.expr(&c[0])?,self.expr(&c[1])?){(V::List(h),V::Int(i))=>{let xs=self.list(n,h)?;usize::try_from(i).ok().and_then(|i|xs.get(i)).cloned().ok_or_else(||error(n,"RUN002","index out of bounds"))?},_=>return Err(error(n,"RUN003","unsupported index"))},
 "record"=>{let mut fields=HashMap::new();for f in &c[1..]{fields.insert(f.children[0].text.clone(),self.expr(&f.children[1])?);}V::Record(c[0].text.clone(),fields)},
 "member"=>{if c[0].kind=="identifier" && self.enums.contains_key(&c[0].text) && self.lookup(&c[0]).is_err(){V::Enum(c[0].text.clone(),c[1].text.clone(),vec![])}else{match self.expr(&c[0])?{V::Record(_,fields)=>fields.get(&c[1].text).cloned().ok_or_else(||error(n,"RUN003","unknown field"))?,_=>return Err(error(n,"RUN003","unsupported member"))}}},
 "try"=>match self.expr(&c[0])? {V::Ok(v)=>*v,V::Err(v)=>{self.propagated=Some(V::Err(v));return Err(error(n,"INTERNAL_PROPAGATE","early return"));},_=>return Err(error(n,"RUN003","expected Result"))},
 "call"=>{if c[0].kind=="identifier" && matches!(c[0].text.as_str(),"Ok"|"Err"|"Some"){let v=Box::new(self.expr(&c[1])?);return Ok(match c[0].text.as_str(){"Ok"=>V::Ok(v),"Err"=>V::Err(v),_=>V::Some(v)});}if c[0].kind=="member" && c[0].children[0].kind=="identifier" && self.enums.contains_key(&c[0].children[0].text){let args=c[1..].iter().map(|x|self.expr(x)).collect::<R<Vec<_>>>()?;return Ok(V::Enum(c[0].children[0].text.clone(),c[0].children[1].text.clone(),args));}if c[0].kind!="identifier"{return Err(error(n,"RUN003","unsupported call"));}let args=c[1..].iter().map(|x|self.expr(x)).collect::<R<Vec<_>>>()?;if let Some(b)=crate::stdlib::resolve(&c[0].text){self.builtin(n,b,args)?}else if self.records.contains_key(&c[0].text){V::Record(c[0].text.clone(),HashMap::new())}else{let f=self.funcs.get(&c[0].text).copied().ok_or_else(||error(n,"RUN003","unsupported call target"))?;self.call(f,args)?}},
 _=>return Err(error(n,"RUN003","unsupported runtime expression"))})}
 fn builtin(&mut self,n:&Node,b:crate::stdlib::Builtin,args:Vec<V>)->R<V>{
 use crate::stdlib::Builtin::*;
 let bad=||error(n,"RUN003","invalid builtin arguments");
 let limit=||error(n,"RUN004","builtin size limit");
 let text=|v:&V|->R<String>{match v{V::Int(i)=>Ok(i.to_string()),V::Byte(i)=>Ok(i.to_string()),V::Float32(i)=>Ok(i.to_string()),V::Float(i)=>Ok(i.to_string()),V::Decimal(i)=>Ok(i.to_string()),V::Bool(b)=>Ok(b.to_string()),V::Str(s)=>Ok(s.clone()),_=>Err(bad())}};
 Ok(match (b,args.as_slice()){
 (Print|Println,[v])=>{let s=text(v)?;writeln!(self.out,"{s}").map_err(|_|error(n,"RUN005","output failed"))?;V::Unit},
 (ToString,[v])=>V::Str(text(v)?),
 (FileOpen,[V::Str(path)])=>match crate::resource::FileHandle::open_language(std::path::Path::new(path)){Ok(h)=>V::Ok(Box::new(V::File(h))),Err(_)=>V::Err(Box::new(V::Str("open failed".into())))},
 (FileRead,[V::File(h)])=>match h.read_text(){Ok(s)=>V::Ok(Box::new(V::Str(s))),Err(_)=>V::Err(Box::new(V::Str(if h.is_closed(){"resource closed"}else{"read failed"}.into())))},
 (FileClose,[V::File(h)])=>{h.close();V::Unit},
 (FileClosed,[V::File(h)])=>V::Bool(h.is_closed()),
 (Assert,[V::Bool(true)])=>V::Unit,
 (Assert,[V::Bool(false)])=>return Err(error(n,"RUN006","assertion failed")),
 (Panic,[V::Str(_)])=>return Err(error(n,"RUN006","explicit panic")),
 (Abs,[V::Int(i)])=>V::Int(i.checked_abs().ok_or_else(||error(n,"RUN002","integer overflow"))?),
 (Min,[V::Int(a),V::Int(b)])=>V::Int((*a).min(*b)),
 (Max,[V::Int(a),V::Int(b)])=>V::Int((*a).max(*b)),
 (ByteLength,[V::Str(s)])=>V::Int(s.len() as i64),
 (Len,[V::Str(s)])=>V::Int(s.chars().count() as i64),
 (Len|Length,[V::List(h)])=>V::Int(self.list(n,*h)?.len() as i64),
 (Trim,[V::Str(s)])=>V::Str(s.trim().to_owned()),
 (Contains,[V::Str(s),V::Str(part)])=>V::Bool(s.contains(part)),
 (Replace,[V::Str(s),V::Str(from),V::Str(to)])=>{let mut out=String::new();let mut end=0;for (i,m) in s.match_indices(from.as_str()){let piece=&s[end..i];if out.len().saturating_add(piece.len()).saturating_add(to.len())>1_048_576{return Err(limit());}out.push_str(piece);out.push_str(to);end=i+m.len();}if out.len().saturating_add(s.len()-end)>1_048_576{return Err(limit());}out.push_str(&s[end..]);V::Str(out)},
 (Push,[V::List(h),v])=>{let mut ys=self.list(n,*h)?.clone();if ys.len()>=10_000{return Err(limit());}ys.push(v.clone());self.alloc_list(n,ys)?},
 (Pop,[V::List(h)])=>{let mut ys=self.list(n,*h)?.clone();ys.pop();self.alloc_list(n,ys)?},
 _=>return Err(bad())})}

}
fn bin(n:&Node,op:&str,a:V,b:V)->R<V>{let bad=||error(n,"RUN003","unsupported operands");Ok(match(a,b){(V::Decimal(a),V::Int(b)) if op=="*"=>return bin(n,op,V::Decimal(a),V::Decimal(crate::decimal::Decimal::integer(b))),(V::Int(a),V::Decimal(b)) if op=="*"=>return bin(n,op,V::Decimal(crate::decimal::Decimal::integer(a)),V::Decimal(b)),(V::Decimal(a),V::Decimal(b))=>{let fail=||error(n,"RUN002","decimal overflow or division by zero");match op{"=="=>V::Bool(a==b),"!="=>V::Bool(a!=b),"<"|"<="|">"|">="=>{let o=a.compare(b).ok_or_else(fail)?;V::Bool(match op{"<"=>o.is_lt(),"<="=>o.is_le(),">"=>o.is_gt(),_=>o.is_ge()})},_=>V::Decimal(a.arithmetic(op,b).ok_or_else(fail)?) }},(V::Int(a),V::Int(b))=>match op{".."|"..="=>V::Range(a,b,op=="..="),"<"=>V::Bool(a<b),"<="=>V::Bool(a<=b),">"=>V::Bool(a>b),">="=>V::Bool(a>=b),"=="=>V::Bool(a==b),"!="=>V::Bool(a!=b),_=>V::Int(match op{"+"=>a.checked_add(b),"-"=>a.checked_sub(b),"*"=>a.checked_mul(b),"/"=>a.checked_div(b),"%"=>a.checked_rem(b),_=>return Err(bad())}.ok_or_else(||error(n,"RUN002","integer overflow or division by zero"))?)},(V::Float32(a),V::Float32(b))=>match op{"+"=>V::Float32(a+b),"-"=>V::Float32(a-b),"*"=>V::Float32(a*b),"/"=>V::Float32(a/b),"%"=>V::Float32(a%b),"=="=>V::Bool(a==b),"!="=>V::Bool(a!=b),"<"=>V::Bool(a<b),"<="=>V::Bool(a<=b),">"=>V::Bool(a>b),">="=>V::Bool(a>=b),_=>return Err(bad())},(V::Byte(a),V::Byte(b))=>match op{"<"=>V::Bool(a<b),"<="=>V::Bool(a<=b),">"=>V::Bool(a>b),">="=>V::Bool(a>=b),"=="=>V::Bool(a==b),"!="=>V::Bool(a!=b),_=>V::Byte(match op{"+"=>a.checked_add(b),"-"=>a.checked_sub(b),"*"=>a.checked_mul(b),"/"=>a.checked_div(b),"%"=>a.checked_rem(b),_=>return Err(bad())}.ok_or_else(||error(n,"RUN002","byte overflow or division by zero"))?)},(V::Float(a),V::Float(b))=>match op{"+"=>V::Float(a+b),"-"=>V::Float(a-b),"*"=>V::Float(a*b),"/"=>V::Float(a/b),"%"=>V::Float(a%b),"=="=>V::Bool(a==b),"!="=>V::Bool(a!=b),"<"=>V::Bool(a<b),"<="=>V::Bool(a<=b),">"=>V::Bool(a>b),">="=>V::Bool(a>=b),_=>return Err(bad())},(V::Bool(a),V::Bool(b))=>V::Bool(match op{"&&"=>a&&b,"||"=>a||b,"=="=>a==b,"!="=>a!=b,_=>return Err(bad())}),(V::Str(a),V::Str(b))=>V::Bool(match op{"=="=>a==b,"!="=>a!=b,_=>return Err(bad())}),_=>return Err(bad())})}

fn validate(n:&Node,names:&[&str])->R<()> {
 if n.kind=="type" && !matches!(n.children[0].text.as_str(),"Int"|"Byte"|"Float32"|"Float64"|"Decimal"|"Bool"|"String"|"Unit"|"List"|"Range"|"File"|"Result") && !names.contains(&n.children[0].text.as_str()) {return Err(error(n,"RUN003","feature outside experimental runtime subset"));}
 for c in &n.children {validate(c,names)?;} Ok(())
}

fn roots(v:&V,out:&mut Vec<Handle>){let mut work=vec![v];while let Some(v)=work.pop(){match v{V::List(h)=>out.push(*h),V::Some(x)|V::Ok(x)|V::Err(x)=>work.push(x.as_ref()),V::Record(_,fields)=>work.extend(fields.values()),V::Enum(_,_,xs)=>work.extend(xs.iter()),_=>{}}}}
