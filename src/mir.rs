//! Experimental scalar MIR. Mutable slots, not SSA. Unsupported constructs fail closed.
use crate::{Diagnostic,ir::Hir,semantic::Type};
use std::{collections::{HashMap,HashSet},io::Write};
#[derive(Debug,Clone,Copy,PartialEq,Eq)] pub enum Value { Int(i64), Bool(bool), Decimal(crate::decimal::Decimal), Managed(crate::heap::Handle) }
impl Value { fn ty(self)->Type {match self{Self::Int(_)=>Type::Int,Self::Bool(_)=>Type::Bool,Self::Decimal(_)=>Type::Decimal,Self::Managed(_)=>Type::Unit}} }
#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash)] pub enum CleanupReason { Normal, Return(Option<usize>), ResultPropagation(usize), Unwind }
#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)] pub struct InstructionSite { pub block:usize, pub instruction:usize }
#[derive(Debug,Clone,Copy)] struct CleanupContinuation { cleanup_id:usize, resume:Option<InstructionSite>, reason:CleanupReason }
#[derive(Debug,Clone)] pub enum Inst { Builtin(usize,String,Vec<usize>,(usize,usize)), StringOp(usize,String,Vec<usize>), Text(usize,String), FileOpen(usize,usize), FileRead(usize,usize), FileClose(usize), FileClosed(usize,usize), PushCleanup(usize), RunCleanup(usize), RunCleanupExit(usize,CleanupReason), PopCleanup, Assert(usize,(usize,usize)), Panic((usize,usize)), Const(usize,Value), Copy(usize,usize), Binary(usize,String,usize,usize), Print(usize), Invoke(Option<usize>,usize,Vec<(usize,usize)>,(usize,usize)), BinaryAt(usize,String,usize,usize,(usize,usize)), List(usize,Vec<usize>), Index(usize,usize,usize,(usize,usize)), Wrap(usize,String,Option<usize>), IsSome(usize,usize), Unwrap(usize,usize), IsOk(usize,usize), ResultValue(usize,usize,bool), Record(usize,Vec<(String,usize)>), Field(usize,usize,String), Enum(usize,String,Vec<usize>), Layout(Type,bool,Vec<(String,Vec<Type>)>) }
#[derive(Debug,Clone)] pub enum Term { CleanupEnd, Jump(usize), Branch(usize,usize,usize), Return, ReturnValue(usize) }
#[derive(Debug,Clone,Default)] pub struct Block {pub instructions:Vec<Inst>,pub term:Option<Term>}
#[derive(Debug,Clone,Default)] pub struct Mir {pub slots:Vec<Type>,pub blocks:Vec<Block>}
type R<T>=Result<T,Diagnostic>;
fn error(code:&'static str,message:&'static str)->Diagnostic{Diagnostic{code,start:0,end:0,message}}
fn analysis_charge(budget:&mut usize,n:usize)->R<()> {*budget=budget.checked_sub(n).ok_or_else(||error("SRA001","MIR verification budget exceeded"))?;Ok(())}
fn unsupported()->Diagnostic{error("MIR001","unsupported MIR construct")}
fn invalid()->Diagnostic{error("MIR002","invalid MIR")}
fn supported(t:&Type)->bool{match t{Type::String|Type::File|Type::Int|Type::Bool|Type::Decimal|Type::Named(_)=>true,Type::Aggregate(_,a)=>a.iter().all(supported),Type::List(t)|Type::Optional(t)=>supported(t),Type::Result(a,b)=>supported(a)&&supported(b),_=>false}}
struct Lower {m:Mir, at:usize, scopes:Vec<HashMap<String,usize>>, functions:HashMap<String,Hir>, specialized:Vec<crate::ir::SpecializedBody>, entries:Vec<(crate::specialize::Instance,Vec<Type>,usize,Vec<usize>,Option<Type>)>, return_type:Option<Type>, records:HashSet<String>, enums:HashSet<String>, cleanups:Vec<Vec<usize>>}
impl Lower {
 fn block(&mut self)->usize{let id=self.m.blocks.len();self.m.blocks.push(Block::default());id}
 fn slot(&mut self,t:Type)->R<usize>{if !supported(&t){return Err(unsupported())}let id=self.m.slots.len();if id>=4096{return Err(unsupported())}self.m.slots.push(t);Ok(id)}
 fn emit(&mut self,i:Inst){self.m.blocks[self.at].instructions.push(i)}
 fn term(&mut self,t:Term){self.m.blocks[self.at].term=Some(t)}
 fn lookup(&self,s:&str)->R<usize>{self.scopes.iter().rev().find_map(|x|x.get(s)).copied().ok_or_else(unsupported)}
 fn expr(&mut self,n:&Hir)->R<usize>{if self.m.blocks.len()>=1024{return Err(unsupported())}let c=&n.children;match n.kind{
 "string"=>{let mut text=String::new();let mut it=n.text[1..n.text.len()-1].chars();while let Some(ch)=it.next(){text.push(if ch=='\\'{match it.next(){Some('n')=>'\n',Some('r')=>'\r',Some('t')=>'\t',Some(x)=>x,None=>return Err(unsupported())}}else{ch});}let d=self.slot(Type::String)?;self.emit(Inst::Text(d,text));Ok(d)},
 "identifier"=>self.lookup(&n.text),"group"=>self.expr(&c[0]),
 "token" if n.text=="none"=>{let d=self.slot(n.ty.clone().ok_or_else(unsupported)?)?;self.emit(Inst::Wrap(d,"none".into(),None));Ok(d)},
 "record"=>{let mut xs=vec![];for f in &c[1..]{let a=self.expr(&f.children[1])?;xs.push((f.children[0].text.clone(),a));}let d=self.slot(n.ty.clone().ok_or_else(unsupported)?)?;self.emit(Inst::Record(d,xs));Ok(d)},
 "member"=>{let d=self.slot(n.ty.clone().ok_or_else(unsupported)?)?;if c[0].kind=="identifier"&&self.enums.contains(&c[0].text)&&self.lookup(&c[0].text).is_err(){self.emit(Inst::Enum(d,c[1].text.clone(),vec![]));}else{let a=self.expr(&c[0])?;self.emit(Inst::Field(d,a,c[1].text.clone()));}Ok(d)},
 "try"=>{let a=self.expr(&c[0])?;let flag=self.slot(Type::Bool)?;self.emit(Inst::IsOk(flag,a));let yes=self.block();let no=self.block();self.term(Term::Branch(flag,yes,no));self.at=no;let ret=self.return_type.clone().ok_or_else(unsupported)?;let Type::Result(_,e)=ret.clone() else{return Err(unsupported())};let err=self.slot(*e)?;self.emit(Inst::ResultValue(err,a,false));let d=self.slot(ret)?;self.emit(Inst::Wrap(d,"Err".into(),Some(err)));self.cleanup_all(CleanupReason::ResultPropagation(d))?;self.term(Term::ReturnValue(d));self.at=yes;let d=self.slot(n.ty.clone().ok_or_else(unsupported)?)?;self.emit(Inst::ResultValue(d,a,true));Ok(d)},
 "list"=>{let mut xs=vec![];for e in c{xs.push(self.expr(e)?);}let d=self.slot(n.ty.clone().ok_or_else(unsupported)?)?;self.emit(Inst::List(d,xs));Ok(d)},
 "index"=>{let a=self.expr(&c[0])?;let b=self.expr(&c[1])?;let d=self.slot(n.ty.clone().ok_or_else(unsupported)?)?;self.emit(Inst::Index(d,a,b,n.span));Ok(d)},
 "integer"|"token"|"decimal"=>{let v=match n.kind{"integer"=>Value::Int(n.text.parse().map_err(|_|unsupported())?),"decimal"=>Value::Decimal(crate::decimal::Decimal::parse(&n.text).ok_or_else(unsupported)?),_=>match n.text.as_str(){"true"=>Value::Bool(true),"false"=>Value::Bool(false),_=>return Err(unsupported())}};if n.ty.as_ref()!=Some(&v.ty()){return Err(unsupported())}let d=self.slot(v.ty())?;self.emit(Inst::Const(d,v));Ok(d)},
 "binary"=>{let op=&c[1].text;if matches!(op.as_str(),"&&"|"||") {let a=self.expr(&c[0])?;let d=self.slot(Type::Bool)?;self.emit(Inst::Copy(d,a));let rhs=self.block();let join=self.block();if op=="&&"{self.term(Term::Branch(a,rhs,join));}else{self.term(Term::Branch(a,join,rhs));}self.at=rhs;let b=self.expr(&c[2])?;self.emit(Inst::Copy(d,b));self.term(Term::Jump(join));self.at=join;return Ok(d);}if op=="??"{let a=self.expr(&c[0])?;let d=self.slot(n.ty.clone().ok_or_else(unsupported)?)?;let flag=self.slot(Type::Bool)?;self.emit(Inst::IsSome(flag,a));let yes=self.block();let no=self.block();let join=self.block();self.term(Term::Branch(flag,yes,no));self.at=yes;self.emit(Inst::Unwrap(d,a));self.term(Term::Jump(join));self.at=no;let b=self.expr(&c[2])?;self.emit(Inst::Copy(d,b));self.term(Term::Jump(join));self.at=join;return Ok(d);}let a=self.expr(&c[0])?;let b=self.expr(&c[2])?;let d=self.slot(n.ty.clone().ok_or_else(unsupported)?)?;self.emit(Inst::BinaryAt(d,op.clone(),a,b,n.span));Ok(d)},
 "call" if c[0].kind=="identifier"&&matches!(c[0].text.as_str(),"Some"|"Ok"|"Err")=>{let a=self.expr(&c[1])?;let d=self.slot(n.ty.clone().ok_or_else(unsupported)?)?;self.emit(Inst::Wrap(d,c[0].text.clone(),Some(a)));Ok(d)},
 "call" if c[0].kind=="member"&&c[0].children[0].kind=="identifier"&&self.enums.contains(&c[0].children[0].text)=>{let mut xs=vec![];for a in &c[1..]{xs.push(self.expr(a)?);}let d=self.slot(n.ty.clone().ok_or_else(unsupported)?)?;self.emit(Inst::Enum(d,c[0].children[1].text.clone(),xs));Ok(d)},
 "call" if c[0].kind=="identifier"&&self.records.contains(&c[0].text)&&c.len()==1=>{let d=self.slot(n.ty.clone().ok_or_else(unsupported)?)?;self.emit(Inst::Record(d,vec![]));Ok(d)},
 "call"=>self.lower_call(n)?.ok_or_else(unsupported),
 _=>Err(unsupported())}}
 fn lower_call(&mut self,n:&Hir)->R<Option<usize>>{
 let c=&n.children;if c[0].kind!="identifier"{return Err(unsupported())}let name=c[0].text.clone();if matches!(name.as_str(),"file_open"|"file_read"|"file_close"|"file_closed"){if c.len()!=2{return Err(unsupported())}let a=self.expr(&c[1])?;if name=="file_close"{self.emit(Inst::FileClose(a));return Ok(None)}let d=self.slot(n.ty.clone().ok_or_else(unsupported)?)?;self.emit(match name.as_str(){"file_open"=>Inst::FileOpen(d,a),"file_read"=>Inst::FileRead(d,a),_=>Inst::FileClosed(d,a)});return Ok(Some(d))}if matches!(name.as_str(),"byte_length"|"len"|"trim"|"contains") && c.get(1).and_then(|a|a.ty.as_ref())==Some(&Type::String){let mut args=vec![];for a in &c[1..]{args.push(self.expr(a)?);}let d=self.slot(n.ty.clone().ok_or_else(unsupported)?)?;self.emit(Inst::StringOp(d,name,args));return Ok(Some(d))}if matches!(name.as_str(),"replace"|"to_string"|"abs"|"min"|"max"|"length"|"len"|"push"|"pop"){let mut args=vec![];for a in &c[1..]{args.push(self.expr(a)?);}let d=self.slot(n.ty.clone().ok_or_else(unsupported)?)?;self.emit(Inst::Builtin(d,name,args,n.span));return Ok(Some(d))}let f=self.functions.get(&name).cloned().ok_or_else(unsupported)?;
 let mut args=vec![];for a in &c[1..]{let v=self.expr(a)?;let d=self.slot(self.m.slots[v].clone())?;self.emit(Inst::Copy(d,v));args.push(d);}if args.len()!=f.children[2].children.len(){return Err(unsupported())}
 let types=args.iter().map(|a|self.m.slots[*a].clone()).collect::<Vec<_>>();let ret=match n.ty.as_ref(){Some(Type::Unit)=>None,Some(t)=>Some(t.clone()),None=>return Err(unsupported())};
 let key=n.instance.clone().unwrap_or_else(||crate::specialize::Instance{function:name.clone(),args:vec![]});let (entry,params)=if let Some(e)=self.entries.iter().find(|e|e.0==key&&e.1==types){if e.4!=ret{return Err(unsupported())}(e.2,e.3.clone())}else{
 if self.entries.len()>=128{return Err(unsupported())}let body=if f.children[1].children.is_empty(){f.children.last().unwrap().clone()}else{let concrete=n.instance.as_ref().filter(|i|i.function==name).ok_or_else(unsupported)?;self.specialized.iter().find(|b|&b.instance==concrete).ok_or_else(unsupported)?.body.clone()};
 let entry=self.block();let mut params=vec![];let mut scope=HashMap::new();for (param,ty) in f.children[2].children.iter().zip(&types){let d=self.slot(ty.clone())?;params.push(d);scope.insert(param.children[0].text.clone(),d);}self.entries.push((key,types,entry,params.clone(),ret.clone()));
 let saved_at=self.at;let saved_scopes=std::mem::replace(&mut self.scopes,vec![scope]);let saved_cleanup=std::mem::take(&mut self.cleanups);let saved_ret=std::mem::replace(&mut self.return_type,ret.clone());self.at=entry;self.body(&body)?;if self.m.blocks[self.at].term.is_none(){self.term(Term::Return)}self.at=saved_at;self.scopes=saved_scopes;self.return_type=saved_ret;self.cleanups=saved_cleanup;(entry,params)};
 let d=ret.map(|t|self.slot(t)).transpose()?;self.emit(Inst::Invoke(d,entry,params.into_iter().zip(args).collect(),n.span));Ok(d)
 }
 // Capture lexical slot identities, not values. Cleanup observes later assignments.
 fn cleanup(&mut self, items:Vec<usize>) -> R<()> {
   for target in items.into_iter().rev(){self.emit(Inst::RunCleanup(target));}Ok(())
 }
 fn cleanup_all(&mut self,reason:CleanupReason)->R<()> {let groups=self.cleanups.clone();for items in groups.into_iter().rev(){for target in items.into_iter().rev(){self.emit(Inst::RunCleanupExit(target,reason));}}Ok(())}
 fn body(&mut self,n:&Hir)->R<()> {self.scopes.push(HashMap::new());self.cleanups.push(vec![]);for s in &n.children{if self.m.blocks[self.at].term.is_some(){break}self.stmt(s)?;}let items=self.cleanups.pop().unwrap();if self.m.blocks[self.at].term.is_none(){self.cleanup(items)?;}self.scopes.pop();Ok(())}
 fn stmt(&mut self,n:&Hir)->R<()> {if self.m.blocks.len()>=1024{return Err(unsupported())}let c=&n.children;match n.kind{
 "binding"=>{let a=self.expr(c.last().unwrap())?;let d=self.slot(self.m.slots[a].clone())?;self.emit(Inst::Copy(d,a));self.scopes.last_mut().unwrap().insert(c[1].text.clone(),d);},
 "assignment"=>{let d=self.lookup(&c[0].text)?;let a=self.expr(&c[2])?;match c[1].text.as_str(){"="=>self.emit(Inst::Copy(d,a)),"+="|"-="=>self.emit(Inst::BinaryAt(d,c[1].text[..1].into(),d,a,n.span)),_=>return Err(unsupported())}},
 "call" if c.len()==2&&c[0].kind=="identifier"&&matches!(c[0].text.as_str(),"print"|"println")=>{let a=self.expr(&c[1])?;self.emit(Inst::Print(a));},
 "defer"=>{let target=self.block();let next=self.block();self.emit(Inst::PushCleanup(target));self.term(Term::Jump(next));self.at=target;self.body(&c[0])?;self.term(Term::CleanupEnd);self.at=next;self.cleanups.last_mut().ok_or_else(unsupported)?.push(target);},
 "call" if c.len()==2&&c[0].text=="assert"=>{let a=self.expr(&c[1])?;self.emit(Inst::Assert(a,n.span));},
 "call" if c.len()==2&&c[0].text=="panic"&&c[1].kind=="string"=>{self.emit(Inst::Panic(n.span));},
 "call"=>{self.lower_call(n)?;},
 "return"=>{match (self.return_type.clone(),c.first()){(Some(_),Some(e))=>{let a=self.expr(e)?;let d=self.slot(self.m.slots[a].clone())?;self.emit(Inst::Copy(d,a));self.cleanup_all(CleanupReason::Return(Some(d)))?;self.term(Term::ReturnValue(d));},(None,None)=>{self.cleanup_all(CleanupReason::Return(None))?;self.term(Term::Return)},_=>return Err(unsupported())}},
 "if"=>{let a=self.expr(&c[0])?;let yes=self.block();let no=self.block();let join=self.block();self.term(Term::Branch(a,yes,no));self.at=yes;self.body(&c[1])?;if self.m.blocks[self.at].term.is_none(){self.term(Term::Jump(join))}self.at=no;if c.len()==3{if c[2].kind=="if"{self.stmt(&c[2])?}else{self.body(&c[2])?}}if self.m.blocks[self.at].term.is_none(){self.term(Term::Jump(join))}self.at=join;},
 "while"=>{let head=self.block();let body=self.block();let exit=self.block();self.term(Term::Jump(head));self.at=head;let a=self.expr(&c[0])?;self.term(Term::Branch(a,body,exit));self.at=body;self.body(&c[1])?;if self.m.blocks[self.at].term.is_none(){self.term(Term::Jump(head))}self.at=exit;},
 // Preserve expression effects and traps without creating a binding.
 _=>{self.expr(n)?;}}Ok(())}
}
pub fn lower(bytes:&[u8])->R<Mir>{lower_ast(crate::parser::parse(bytes)?) }
pub fn lower_ast(ast:crate::parser::Node)->R<Mir>{let layouts=crate::semantic::aggregate_layouts_ast(ast.clone())?;let p=crate::semantic::typed_ir(ast)?;let f=p.root.children.iter().find(|n|n.kind=="function"&&n.children[0].text=="main").ok_or_else(unsupported)?;if !f.children[1].children.is_empty()||!f.children[2].children.is_empty()||(f.children.len()!=4 && !(f.children.len()==5 && f.children[3].children[0].text=="Unit" && f.children[3].children.len()==1))||p.root.children.iter().any(|n|!matches!(n.kind,"function"|"import"|"struct"|"enum")){return Err(unsupported())}let mut l=Lower{m:Mir::default(),at:0,scopes:vec![],functions:p.root.children.iter().filter(|n|n.kind=="function").map(|n|(n.children[0].text.clone(),n.clone())).collect(),specialized:p.specializations,entries:vec![],return_type:None,records:p.root.children.iter().filter(|n|n.kind=="struct").map(|n|n.children[0].text.clone()).collect(),enums:p.root.children.iter().filter(|n|n.kind=="enum").map(|n|n.children[0].text.clone()).collect(),cleanups:vec![]};l.block();for layout in layouts{let name=match &layout.ty{Type::Named(n)|Type::Aggregate(n,_)=>n,_=>return Err(invalid())};let record=l.records.contains(name);l.emit(Inst::Layout(layout.ty,record,layout.members));}l.body(f.children.last().unwrap())?;if l.m.blocks[l.at].term.is_none(){l.term(Term::Return)}verify(&l.m)?;Ok(l.m)}
/// Partition cleanup regions by canonical entry; nested registrations are not normal edges.
pub(crate) fn cleanup_owners(m:&Mir,budget:&mut usize)->R<Vec<Option<usize>>>{
 let mut owners=vec![None;m.blocks.len()];
 for entry in m.blocks.iter().flat_map(|b|&b.instructions).filter_map(|i|if let Inst::PushCleanup(t)=i{Some(*t)}else{None}){
  let mut todo=vec![entry];while let Some(b)=todo.pop(){analysis_charge(budget,1)?;
   let owner=owners.get_mut(b).ok_or_else(invalid)?;match *owner{Some(old) if old==entry=>continue,Some(_)=>return Err(invalid()),None=>*owner=Some(entry)}
   match m.blocks[b].term.as_ref().ok_or_else(invalid)?{Term::Jump(t)=>todo.push(*t),Term::Branch(_,a,c)=>{todo.push(*a);todo.push(*c)},Term::CleanupEnd=>{},_=>return Err(invalid())}
  }
 }
 for (b,block) in m.blocks.iter().enumerate(){analysis_charge(budget,1)?;let check=|t:usize|if owners.get(t)==Some(&owners[b]){Ok(())}else{Err(invalid())};
  match block.term.as_ref().ok_or_else(invalid)?{Term::Jump(t)=>check(*t)?,Term::Branch(_,a,c)=>{check(*a)?;check(*c)?},_=>{}}
  for i in &block.instructions{analysis_charge(budget,1)?;if let Inst::Invoke(_,t,_,_)=i{if owners.get(*t)!=Some(&None){return Err(invalid())}}}
 }
 if owners.first()!=Some(&None){return Err(invalid())}Ok(owners)
}
fn nominal(t:&Type)->bool{matches!(t,Type::Named(_)|Type::Aggregate(_, _))}
fn binary_type(op:&str,a:&Type,b:&Type)->R<Type>{if op=="*"&&matches!((a,b),(Type::Decimal,Type::Int)|(Type::Int,Type::Decimal)){return Ok(Type::Decimal)}if a!=b{return Err(invalid())}match (op,a){("+"|"-"|"*"|"/"|"%",Type::Int)=>Ok(Type::Int),("+"|"-"|"*"|"/"|"%",Type::Decimal)=>Ok(Type::Decimal),("<"|"<="|">"|">=",Type::Int|Type::Decimal)|("=="|"!=",Type::Int|Type::Bool|Type::Decimal)=>Ok(Type::Bool),_=>Err(invalid())}}
pub(crate) fn operands(i:&Inst)->(Vec<usize>,Option<usize>){match i{Inst::Builtin(d,_,a,_)=>(a.clone(),Some(*d)),Inst::StringOp(d,_,a)=>(a.clone(),Some(*d)),Inst::Text(d,_)=>(vec![],Some(*d)),Inst::FileOpen(d,a)|Inst::FileRead(d,a)|Inst::FileClosed(d,a)=>(vec![*a],Some(*d)),Inst::FileClose(a)=>(vec![*a],None),Inst::RunCleanupExit(_,reason)=>(match reason{CleanupReason::Return(Some(s))|CleanupReason::ResultPropagation(s)=>vec![*s],_=>vec![]},None),Inst::PushCleanup(_)|Inst::RunCleanup(_)|Inst::PopCleanup|Inst::Panic(_)|Inst::Layout(..)=>(vec![],None),Inst::Assert(a,_)=>(vec![*a],None),Inst::Const(d,_) =>(vec![],Some(*d)),Inst::Copy(d,a)=>(vec![*a],Some(*d)),Inst::Binary(d,_,a,b)|Inst::BinaryAt(d,_,a,b,_)=>(vec![*a,*b],Some(*d)),Inst::Print(a)=>(vec![*a],None),Inst::Invoke(d,_,args,_)=>(args.iter().map(|x|x.1).collect(),*d),Inst::List(d,x)=>(x.clone(),Some(*d)),Inst::Index(d,a,b,_)=>(vec![*a,*b],Some(*d)),Inst::Wrap(d,_,a)=>(a.iter().copied().collect(),Some(*d)),Inst::IsSome(d,a)|Inst::Unwrap(d,a)|Inst::IsOk(d,a)|Inst::ResultValue(d,a,_)|Inst::Field(d,a,_)=>(vec![*a],Some(*d)),Inst::Record(d,x)=>(x.iter().map(|x|x.1).collect(),Some(*d)),Inst::Enum(d,_,x)=>(x.clone(),Some(*d))}}
pub fn verify(m:&Mir)->R<()> {let mut budget=20_000_000;verify_with_budget(m,&mut budget)}
pub(crate) fn verify_with_budget(m:&Mir,budget:&mut usize)->R<()> {let n=m.blocks.len();if n==0||n>1024||m.slots.len()>4096||m.blocks.iter().map(|b|b.instructions.len()).sum::<usize>()>65536||m.slots.iter().any(|t|!supported(&t)){return Err(invalid())}let ty=|s:usize|m.slots.get(s).ok_or_else(invalid);let mut layouts:Vec<(&Type,bool,&Vec<(String,Vec<Type>)>)>=Vec::new();for (id,b) in m.blocks.iter().enumerate(){for i in &b.instructions{if let Inst::Layout(t,record,members)=i{if id!=0||!nominal(t)||layouts.iter().any(|(old,_,_)|*old==t)||members.iter().any(|(_,v)|*record&&v.len()!=1){return Err(invalid())}let mut names=HashSet::new();if members.iter().any(|(k,_)|!names.insert(k)){return Err(invalid())}layouts.push((t,*record,members));}}}let layout=|t:&Type|layouts.iter().find(|(k,_,_)|*k==t).map(|(_,r,m)|(*r,*m)).ok_or_else(invalid);let mut edges=vec![vec![];n];let mut entries:HashMap<usize,(HashSet<usize>,Option<Type>)>=HashMap::from([(0,(HashSet::new(),None))]);for (id,b) in m.blocks.iter().enumerate(){for i in &b.instructions{match i{Inst::Builtin(_,_,_,span)|Inst::BinaryAt(_,_,_,_,span)|Inst::Index(_,_,_,span)|Inst::Invoke(_,_,_,span)|Inst::Assert(_,span)|Inst::Panic(span) if span.0>span.1=>return Err(invalid()),_=>{}}match i{Inst::Builtin(d,op,a,_)=>{let ts=a.iter().map(|x|ty(*x)).collect::<R<Vec<_>>>()?;let dt=ty(*d)?;let ok=match (op.as_str(),ts.as_slice()) {("replace",[Type::String,Type::String,Type::String])=>dt==&Type::String,("to_string",[Type::Int|Type::Bool|Type::Decimal|Type::String])=>dt==&Type::String,("abs",[Type::Int])|("min"|"max",[Type::Int,Type::Int])=>dt==&Type::Int,("len"|"length",[Type::List(_)])=>dt==&Type::Int,("pop",[t @ Type::List(_)])=>dt==*t,("push",[t @ Type::List(item),v])=>dt==*t&&item.as_ref()==*v,_=>false};if !ok{return Err(invalid())}},Inst::StringOp(d,op,a)=>{let (count,t)=match op.as_str(){"byte_length"|"len"=>(1,Type::Int),"trim"=>(1,Type::String),"contains"=>(2,Type::Bool),_=>return Err(invalid())};if a.len()!=count||ty(*d)?!=&t{return Err(invalid())}for x in a{if ty(*x)?!=&Type::String{return Err(invalid())}}},Inst::Text(d,s)=>{if ty(*d)?!=&Type::String||s.len()>1_048_576{return Err(invalid())}},Inst::FileOpen(d,a)=>{if ty(*a)?!=&Type::String||ty(*d)?!=&Type::Result(Box::new(Type::File),Box::new(Type::String)){return Err(invalid())}},Inst::FileRead(d,a)=>{if ty(*a)?!=&Type::File||ty(*d)?!=&Type::Result(Box::new(Type::String),Box::new(Type::String)){return Err(invalid())}},Inst::FileClose(a)=>{if ty(*a)?!=&Type::File{return Err(invalid())}},Inst::FileClosed(d,a)=>{if ty(*a)?!=&Type::File||ty(*d)?!=&Type::Bool{return Err(invalid())}},Inst::PushCleanup(t)|Inst::RunCleanup(t)|Inst::RunCleanupExit(t,_)=>{if *t>=n||*t==0{return Err(invalid())}},Inst::PopCleanup=>return Err(invalid()),Inst::Panic(_)|Inst::Layout(..)=>{},Inst::Assert(a,_)=>{if ty(*a)?!=&Type::Bool{return Err(invalid())}},Inst::Const(d,v)=>if matches!(v,Value::Managed(_))||ty(*d)?!=&v.ty(){return Err(invalid())},Inst::Copy(d,a)=>if ty(*d)?!=ty(*a)?{return Err(invalid())},Inst::Binary(d,op,a,b)|Inst::BinaryAt(d,op,a,b,_)=>if ty(*d)?!=&binary_type(op,ty(*a)?,ty(*b)?)?{return Err(invalid())},Inst::Print(a)=>{if !matches!(ty(*a)?,Type::Int|Type::Bool|Type::Decimal|Type::String){return Err(invalid())}},
 Inst::List(d,x)=>{if let Type::List(t)=ty(*d)?{for a in x{if ty(*a)?!=t.as_ref(){return Err(invalid())}}}else{return Err(invalid())}},
 Inst::Index(d,a,b,_)=>{if ty(*b)?!=&Type::Int{return Err(invalid())}if let Type::List(t)=ty(*a)?{if ty(*d)?!=t.as_ref(){return Err(invalid())}}else{return Err(invalid())}},
 Inst::Wrap(d,k,a)=>{match (ty(*d)?,k.as_str(),a){(Type::Optional(_),"none",None)=>{},(Type::Optional(t),"Some",Some(a))|(Type::Result(t,_),"Ok",Some(a))|(Type::Result(_,t),"Err",Some(a)) if ty(*a)?==t.as_ref()=>{},_=>return Err(invalid())}},
 Inst::IsSome(d,a)=>{if ty(*d)?!=&Type::Bool||!matches!(ty(*a)?,Type::Optional(_)){return Err(invalid())}},
 Inst::Record(d,x)=>{let (record,members)=layout(ty(*d)?)?;if !record||x.len()!=members.len(){return Err(invalid())}let mut seen=HashSet::new();for(k,a)in x{if !seen.insert(k)||!members.iter().any(|(name,v)|name==k&&v.first()==ty(*a).ok()){return Err(invalid())}}},Inst::Enum(d,k,x)=>{let (record,members)=layout(ty(*d)?)?;let v=&members.iter().find(|(name,_)|name==k).ok_or_else(invalid)?.1;if record||v.len()!=x.len(){return Err(invalid())}for (t,a) in v.iter().zip(x){if t!=ty(*a)?{return Err(invalid())}}},Inst::Field(d,a,k)=>{let (record,members)=layout(ty(*a)?)?;if !record||!members.iter().any(|(name,v)|name==k&&v.first()==ty(*d).ok()){return Err(invalid())}},Inst::IsOk(d,a)=>{if ty(*d)?!=&Type::Bool||!matches!(ty(*a)?,Type::Result(_, _)){return Err(invalid())}},Inst::ResultValue(d,a,ok)=>{if let Type::Result(t,e)=ty(*a)?{if ty(*d)?!=if *ok{t.as_ref()}else{e.as_ref()}{return Err(invalid())}}else{return Err(invalid())}},Inst::Unwrap(d,a)=>{if let Type::Optional(t)=ty(*a)?{if ty(*d)?!=t.as_ref(){return Err(invalid())}}else{return Err(invalid())}},Inst::Invoke(d,target,args,_)=>{if *target==0||*target>=n{return Err(invalid())}let mut params=HashSet::new();for (p,a) in args{if ty(*p)?!=ty(*a)?||!params.insert(*p){return Err(invalid())}}let ret=d.map(|s|ty(s).cloned()).transpose()?;let signature=(params,ret);if let Some(old)=entries.insert(*target,signature.clone()){if old!=signature{return Err(invalid())}}}}}edges[id]=match b.term.as_ref().ok_or_else(invalid)?{Term::CleanupEnd|Term::Return=>vec![],Term::ReturnValue(a)=>{ty(*a)?;vec![]},Term::Jump(t)=>vec![*t],Term::Branch(a,t,f)=>{if ty(*a)?!=&Type::Bool{return Err(invalid())}vec![*t,*f]}};for (pos,i) in b.instructions.iter().enumerate(){if let Inst::RunCleanupExit(_,reason)=i{
 let payload=match reason{CleanupReason::Return(v)=>*v,CleanupReason::ResultPropagation(v)=>{if !matches!(ty(*v)?,Type::Result(..)){return Err(invalid())}Some(*v)},_=>return Err(invalid())};
 if let Some(v)=payload{ty(v)?;}
 if let Some(next)=b.instructions.get(pos+1){if !matches!(next,Inst::RunCleanupExit(_,r) if r==reason){return Err(invalid())}}else if !match (payload,b.term.as_ref()){(None,Some(Term::Return))=>true,(Some(v),Some(Term::ReturnValue(a)))=>v==*a,_=>false}{return Err(invalid())}
 }if let Inst::PushCleanup(t)=i{if pos+1!=b.instructions.len()||!matches!(b.term.as_ref(),Some(Term::Jump(_))){return Err(invalid())}edges[id].push(*t);}}if edges[id].iter().any(|t|*t>=n){return Err(invalid())}}
 // A propagation dispatch must originate in the false arm of a Result test.
 // Lowering emits extraction and Err construction immediately before the dispatch chain.
 for (id,b) in m.blocks.iter().enumerate(){
  if let Some((pos,payload))=b.instructions.iter().enumerate().find_map(|(j,i)|match i{Inst::RunCleanupExit(_,CleanupReason::ResultPropagation(p))=>Some((j,*p)),_=>None}){
   let (err,source)=match b.instructions.get(..pos){Some(prefix)=>match prefix{[..,Inst::ResultValue(e,a,false),Inst::Wrap(d,k,Some(v))] if *d==payload&&k=="Err"&&e==v=>(*e,*a),_=>return Err(invalid())},None=>return Err(invalid())};
   if err==source||err==payload||source==payload||pos!=2{return Err(invalid())}
   let mut predecessors=0;
   for pred in &m.blocks{analysis_charge(budget,1)?;match pred.term.as_ref(){
    Some(Term::Branch(flag,yes,no)) if *no==id&&*yes!=id=>{if !matches!(pred.instructions.last(),Some(Inst::IsOk(d,a)) if d==flag&&*a==source){return Err(invalid())}predecessors+=1;},
    Some(Term::Jump(t)) if *t==id=>return Err(invalid()),
    Some(Term::Branch(_,yes,no)) if *yes==id||*no==id=>return Err(invalid()),_=>{}}
    for op in &pred.instructions{analysis_charge(budget,1)?;if matches!(op,Inst::Invoke(_,t,_,_)|Inst::PushCleanup(t) if *t==id){return Err(invalid())}}
   }if predecessors==0||id==0{return Err(invalid())}
  }
 }
 let owners=cleanup_owners(m,budget)?;
 // Return/error slots are immutable across the cleanup chain in the same frame.
 // Calls have separate slots; nested registrations must also be checked.
 for block in &m.blocks{for i in &block.instructions{if let Inst::RunCleanupExit(t,CleanupReason::Return(Some(payload))|CleanupReason::ResultPropagation(payload))=i{
  let mut seen=HashSet::new();let mut todo=vec![*t];while let Some(region)=todo.pop(){if !seen.insert(region){continue}for (b,owner) in owners.iter().enumerate(){analysis_charge(budget,1)?;if *owner!=Some(region){continue}for op in &m.blocks[b].instructions{analysis_charge(budget,1)?;if operands(op).1==Some(*payload){return Err(invalid())}if let Inst::PushCleanup(child)=op{todo.push(*child);}}}}
 }}}
 // Each callable CFG has its own entry and parameter initialization set.
 let mut owned=HashSet::new();let mut registrations=HashSet::new();for b in &m.blocks{for i in &b.instructions{if let Inst::PushCleanup(t)=i{if !registrations.insert(*t){return Err(invalid())}}}}for b in &m.blocks{match b.term.as_ref(){Some(Term::Jump(t)) if registrations.contains(t)=>return Err(invalid()),Some(Term::Branch(_,a,b)) if registrations.contains(a)||registrations.contains(b)=>return Err(invalid()),_=>{}}}let mut entry_order:Vec<_>=entries.keys().copied().collect();entry_order.sort_unstable();for entry in entry_order{let (params,ret)=&entries[&entry];let mut reachable=HashSet::new();let mut todo=vec![entry];while let Some(b)=todo.pop(){if reachable.insert(b){if !owned.insert(b)|| (b!=entry&&entries.contains_key(&b)){return Err(invalid())}todo.extend(edges[b].iter().copied());}}
 // Cleanup stack shape must agree at every CFG join. Exceptional entry consumes its registration.
 let mut states:HashMap<usize,(Vec<usize>,Option<(usize,Vec<usize>)>)>=HashMap::from([(entry,(vec![],None))]);let mut work=vec![entry];while let Some(b)=work.pop(){analysis_charge(budget,states[&b].0.len().saturating_add(states[&b].1.as_ref().map_or(0,|(_,v)|v.len()))+1)?;let (mut active,exceptional)=states[&b].clone();let mut successors=vec![];for i in &m.blocks[b].instructions{analysis_charge(budget,active.len().saturating_add(exceptional.as_ref().map_or(0,|(_,v)|v.len()))+1)?;match i{Inst::PushCleanup(t)=>{successors.push((*t,(active.clone(),Some((*t,active.clone())))));if active.contains(t){return Err(invalid())}active.push(*t);if active.len()>1024{return Err(invalid())}},Inst::RunCleanup(t)|Inst::RunCleanupExit(t,_)=>{if exceptional.as_ref().map_or(false,|(_,base)|active.len()<=base.len())||active.pop()!=Some(*t){return Err(invalid())}},Inst::PopCleanup=>return Err(invalid()),_=>{}}}match m.blocks[b].term.as_ref().ok_or_else(invalid)?{Term::CleanupEnd=>{if exceptional.as_ref().map(|(_,base)|base)!=Some(&active){return Err(invalid())}},Term::Return|Term::ReturnValue(_)=>{if exceptional.is_some()||!active.is_empty(){return Err(invalid())}},Term::Jump(t)=>successors.push((*t,(active.clone(),exceptional.clone()))),Term::Branch(_,t,f)=>{successors.push((*t,(active.clone(),exceptional.clone())));successors.push((*f,(active,exceptional)));}}for (t,state) in successors{if let Some(old)=states.get(&t){if old!=&state{return Err(invalid())}}else{states.insert(t,state);work.push(t);}}}
 let mut reachable:Vec<_>=reachable.into_iter().collect();reachable.sort_unstable();analysis_charge(budget,n.saturating_mul(m.slots.len()+1))?;// Bound the logical initialization matrix before allocating it.
 if n.saturating_mul(m.slots.len())>2_097_152{return Err(error("SRA001","initialization matrix limit exceeded"))}let all:HashSet<usize>=(0..m.slots.len()).collect();let mut ins=vec![all.clone();n];ins[entry]=params.clone();loop{let mut changed=false;for &b in &reachable{if b==entry{continue}analysis_charge(budget,m.slots.len()+1)?;let mut next=all.clone();for &p in &reachable{analysis_charge(budget,edges[p].len()+1)?;if edges[p].contains(&b){analysis_charge(budget,m.slots.len().saturating_mul(2).saturating_add(m.blocks[p].instructions.len()+1))?;let mut out=ins[p].clone();for i in &m.blocks[p].instructions{if let Some(d)=operands(i).1{out.insert(d);}}next.retain(|x|out.contains(x));}}if next!=ins[b]{ins[b]=next;changed=true}}if !changed{break}}
 for b in reachable{let mut initialized=ins[b].clone();for i in &m.blocks[b].instructions{let (reads,write)=operands(i);if reads.iter().any(|s|!initialized.contains(s)){return Err(invalid())}if let Some(d)=write{initialized.insert(d);}}match m.blocks[b].term.as_ref().ok_or_else(invalid)?{Term::Branch(a,_,_) if !initialized.contains(a)=>return Err(invalid()),Term::Return if ret.is_some()=>return Err(invalid()),Term::ReturnValue(a) if !initialized.contains(a)||ret.as_ref()!=Some(ty(*a)?)=>return Err(invalid()),_=>{}}}}Ok(())}

fn eval(op:&str,a:Value,b:Value)->R<Value>{use Value::*;let overflow=||error("RUN002","integer overflow or division by zero");Ok(match (a,b){(Decimal(a),Int(b)) if op=="*"=>return eval(op,Decimal(a),Decimal(crate::decimal::Decimal::integer(b))),(Int(a),Decimal(b)) if op=="*"=>return eval(op,Decimal(crate::decimal::Decimal::integer(a)),Decimal(b)),(Decimal(a),Decimal(b))=>{let o=a.compare(b).ok_or_else(invalid)?;match op{"=="=>Bool(a==b),"!="=>Bool(a!=b),"<"=>Bool(o.is_lt()),"<="=>Bool(o.is_le()),">"=>Bool(o.is_gt()),">="=>Bool(o.is_ge()),_=>Decimal(a.arithmetic(op,b).ok_or_else(||error("RUN002","decimal overflow or division by zero"))?)}},(Int(a),Int(b))=>match op{"+"=>Int(a.checked_add(b).ok_or_else(overflow)?),"-"=>Int(a.checked_sub(b).ok_or_else(overflow)?),"*"=>Int(a.checked_mul(b).ok_or_else(overflow)?),"/"=>Int(a.checked_div(b).ok_or_else(overflow)?),"%"=>Int(a.checked_rem(b).ok_or_else(overflow)?),"<"=>Bool(a<b),"<="=>Bool(a<=b),">"=>Bool(a>b),">="=>Bool(a>=b),"=="=>Bool(a==b),"!="=>Bool(a!=b),_=>return Err(invalid())},(Bool(a),Bool(b))=>match op{"=="=>Bool(a==b),"!="=>Bool(a!=b),_=>return Err(invalid())},_=>return Err(invalid())})}
// Normal CFG liveness; root_maps adds conservative cleanup operand pins.
fn live_transfer(i:&Inst,live:&mut HashSet<usize>){let (uses,def)=operands(i);if let Some(d)=def{live.remove(&d);}live.extend(uses);}
fn live_end(m:&Mir,b:usize,ins:&[HashSet<usize>])->HashSet<usize>{match m.blocks[b].term.as_ref().unwrap(){Term::Jump(t)=>ins[*t].clone(),Term::Branch(a,t,f)=>{let mut x=ins[*t].clone();x.extend(ins[*f].iter().copied());x.insert(*a);x},Term::ReturnValue(a)=>HashSet::from([*a]),_=>HashSet::new()}}
fn liveness(m:&Mir)->Option<Vec<HashSet<usize>>>{
 if m.blocks.iter().any(|b|b.instructions.iter().any(|i|matches!(i,Inst::FileOpen(..)|Inst::FileRead(..)|Inst::FileClose(..)|Inst::FileClosed(..)))){return None}
 // Bound analysis work; fallback preserves correctness, not precision.
 let mut ins=vec![HashSet::new();m.blocks.len()];let mut budget=2_000_000usize;
 loop{let mut changed=false;for b in (0..m.blocks.len()).rev(){budget=budget.checked_sub(m.blocks[b].instructions.len().saturating_add(m.slots.len()).saturating_add(1))?;let mut x=live_end(m,b,&ins);for i in m.blocks[b].instructions.iter().rev(){live_transfer(i,&mut x);}if x!=ins[b]{ins[b]=x;changed=true;}}if !changed{return Some(ins)}}
}
// Precompute bounded root maps; fall back to conservative roots if the budget is exceeded.
pub(crate) fn root_maps(m:&Mir)->Option<Vec<Vec<Vec<usize>>>>{
 let ins=liveness(m)?;let mut pinned=HashSet::new();let mut seen=HashSet::new();let mut work:Vec<usize>=m.blocks.iter().flat_map(|b|b.instructions.iter()).filter_map(|i|if let Inst::PushCleanup(t)=i{Some(*t)}else{None}).collect();while let Some(b)=work.pop(){if !seen.insert(b){continue}for i in &m.blocks[b].instructions{pinned.extend(operands(i).0);}match m.blocks[b].term.as_ref()?{Term::Jump(t)=>work.push(*t),Term::Branch(a,t,f)=>{pinned.insert(*a);work.push(*t);work.push(*f);},Term::ReturnValue(a)=>{pinned.insert(*a);},_=>{}}}let mut budget=2_000_000usize;let mut maps=Vec::new();
 for (b,block) in m.blocks.iter().enumerate(){let mut live=live_end(m,b,&ins);let mut row=Vec::new();
 for i in (0..=block.instructions.len()).rev(){if i<block.instructions.len(){live_transfer(&block.instructions[i],&mut live);}budget=budget.checked_sub(live.len().saturating_add(pinned.len()).saturating_add(1))?;let mut slots:Vec<_>=live.union(&pinned).copied().collect();slots.sort_unstable();row.push(slots);}
 row.reverse();maps.push(row);}Some(maps)
}
#[derive(Debug,Default)] pub struct Profile {pub verify_ns:u128,pub maps_ns:u128,pub execute_ns:u128,pub gc_ns:u128,pub gc_validation_ns:u128,pub gc_mark_ns:u128,pub gc_sweep_ns:u128,pub collections:usize,pub allocations:usize,pub peak_bytes:usize,pub root_scans:usize,pub scan_ns:u128,pub prune_ns:u128,pub alloc_ns:u128,pub root_growths:usize,pub steps:usize,pub precise:bool,pub gc_samples_ns:Vec<u128>,pub allocation_samples_ns:Vec<u128>}
#[cfg(not(feature="control"))]
pub fn profile<W:Write>(m:&Mir,mut out:W)->R<Profile>{let mut p=Profile::default();let t=std::time::Instant::now();verify(m)?;p.verify_ns=t.elapsed().as_nanos();let t=std::time::Instant::now();execute::<W,true>(m,0,vec![None;m.slots.len()],&mut out,&mut 100_000,1,Some(&mut p),false,None,None)?;p.execute_ns=t.elapsed().as_nanos();Ok(p)}
/// Experimental scheduling only; pressure collection and root rules unchanged.
pub fn run_adaptive<W:Write>(m:&Mir,mut out:W)->R<()> {verify(m)?;execute::<W,false>(m,0,vec![None;m.slots.len()],&mut out,&mut 100_000,1,None,true,None,None)?;Ok(())}
#[cfg(not(feature="control"))]
pub fn profile_adaptive<W:Write>(m:&Mir,mut out:W)->R<Profile>{let mut p=Profile::default();let t=std::time::Instant::now();verify(m)?;p.verify_ns=t.elapsed().as_nanos();let t=std::time::Instant::now();execute::<W,true>(m,0,vec![None;m.slots.len()],&mut out,&mut 100_000,1,Some(&mut p),true,None,None)?;p.execute_ns=t.elapsed().as_nanos();Ok(p)}
/// Borrowed immutable verified plan. Safe Rust prevents mutation while borrowed.
struct ExecutionMetadata { managed:Vec<usize>, live:Option<Vec<Vec<Vec<usize>>>> }
impl ExecutionMetadata { fn new(m:&Mir)->Self { let managed:Vec<usize>=m.slots.iter().enumerate().filter_map(|(i,t)|if matches!(t,Type::Int|Type::Bool|Type::Decimal|Type::Unit){None}else{Some(i)}).collect();let live=if managed.is_empty(){None}else{root_maps(m)};Self{managed,live} } }
pub struct PreparedMir<'a>{mir:&'a Mir,scalar:bool,scalar_calls:bool,metadata:std::sync::OnceLock<ExecutionMetadata>}
impl<'a> PreparedMir<'a>{
 pub fn new(m:&'a Mir)->R<Self>{verify(m)?;Ok(Self{mir:m,scalar:scalar_eligible(m),scalar_calls:scalar_calls_eligible(m),metadata:std::sync::OnceLock::new()})}
 pub fn is_scalar(&self)->bool{self.scalar}
 pub fn run<W:Write>(&self,mut out:W)->R<()>{if self.scalar{scalar_execute(self.mir,&mut out)}else if self.scalar_calls{scalar_call_execute(self.mir,&mut out)}else{self.run_general(out)}}
 pub fn run_general<W:Write>(&self,mut out:W)->R<()>{execute::<W,false>(self.mir,0,vec![None;self.mir.slots.len()],&mut out,&mut 100_000,1,None,false,Some(self.metadata.get_or_init(||ExecutionMetadata::new(self.mir))),None)?;Ok(())}
 pub fn prepare_metadata(&self){self.metadata.get_or_init(||ExecutionMetadata::new(self.mir));}
}
pub fn run<W:Write>(m:&Mir,out:W)->R<()>{PreparedMir::new(m)?.run(out)}
fn scalar_eligible(m:&Mir)->bool{m.slots.iter().all(|t|matches!(t,Type::Int|Type::Bool))&&m.blocks.iter().all(|b|matches!(b.term.as_ref(),Some(Term::Jump(_)|Term::Branch(..)|Term::Return))&&b.instructions.iter().all(|i|matches!(i,Inst::Const(..)|Inst::Copy(..)|Inst::Binary(..)|Inst::BinaryAt(..)|Inst::Print(..))))}
// Strict whitelist: no calls, cleanup, resources or managed allocations.
fn scalar_execute<W:Write>(m:&Mir,out:&mut W)->R<()>{
 let mut slots=vec![None;m.slots.len()];let mut pc=0;let mut fuel=100_000usize;
 let get=|s:&[Option<Value>],i:usize|s[i].ok_or_else(invalid);
 loop{let b=&m.blocks[pc];for i in &b.instructions{fuel=fuel.checked_sub(1).ok_or_else(||error("RUN004","MIR fuel exhausted"))?;match i{
 Inst::Const(d,v)=>slots[*d]=Some(*v),Inst::Copy(d,a)=>slots[*d]=Some(get(&slots,*a)?),
 Inst::Binary(d,op,a,b)=>slots[*d]=Some(eval(op,get(&slots,*a)?,get(&slots,*b)?)?),
 Inst::BinaryAt(d,op,a,b,span)=>slots[*d]=Some(eval(op,get(&slots,*a)?,get(&slots,*b)?).map_err(|mut e|{e.start=span.0;e.end=span.1;e})?),
 Inst::Print(a)=>{match get(&slots,*a)?{Value::Int(v)=>writeln!(out,"{v}"),Value::Bool(v)=>writeln!(out,"{v}"),_=>return Err(invalid())}.map_err(|_|error("RUN005","output failure"))?;},_=>return Err(invalid())}}
 fuel=fuel.checked_sub(1).ok_or_else(||error("RUN004","MIR fuel exhausted"))?;
 match b.term.as_ref().ok_or_else(invalid)?{Term::Jump(t)=>pc=*t,Term::Branch(a,t,n)=>pc=if get(&slots,*a)?==Value::Bool(true){*t}else{*n},Term::Return=>return Ok(()),_=>return Err(invalid())}}
}
fn scalar_calls_eligible(m:&Mir)->bool{m.slots.iter().all(|t|matches!(t,Type::Int|Type::Bool|Type::Unit))&&m.blocks.iter().all(|b|matches!(b.term.as_ref(),Some(Term::Jump(_)|Term::Branch(..)|Term::Return|Term::ReturnValue(_)))&&b.instructions.iter().all(|i|matches!(i,Inst::Const(..)|Inst::Copy(..)|Inst::Binary(..)|Inst::BinaryAt(..)|Inst::Print(..)|Inst::Invoke(..))))}
fn scalar_call_execute<W:Write>(m:&Mir,out:&mut W)->R<()> {
 let mut stack=vec![Frame{cleanup_ids:vec![],resume_ids:vec![],id:0,pc:0,ip:0,slots:vec![None;m.slots.len()],dest:None,cleanups:vec![],resumes:vec![]}];let mut pool:Vec<Vec<Option<Value>>>=Vec::new();let mut fuel=100_000usize;
 let get=|s:&[Option<Value>],i:usize|s[i].ok_or_else(invalid);
 loop {let depth=stack.len();let f=stack.last_mut().ok_or_else(invalid)?;let b=&m.blocks[f.pc];fuel=fuel.checked_sub(1).ok_or_else(||error("RUN004","MIR fuel exhausted"))?;
 if let Some(i)=b.instructions.get(f.ip){f.ip+=1;match i{
 Inst::Const(d,v)=>f.slots[*d]=Some(*v),Inst::Copy(d,a)=>f.slots[*d]=Some(get(&f.slots,*a)?),
 Inst::Binary(d,op,a,b)=>f.slots[*d]=Some(eval(op,get(&f.slots,*a)?,get(&f.slots,*b)?)?),
 Inst::BinaryAt(d,op,a,b,span)=>f.slots[*d]=Some(eval(op,get(&f.slots,*a)?,get(&f.slots,*b)?).map_err(|mut e|{e.start=span.0;e.end=span.1;e})?),
 Inst::Print(a)=>{match get(&f.slots,*a)?{Value::Int(v)=>writeln!(out,"{v}"),Value::Bool(v)=>writeln!(out,"{v}"),_=>return Err(invalid())}.map_err(|_|error("RUN005","output failure"))?;},
 Inst::Invoke(d,target,args,span)=>{if depth>=64{return Err(Diagnostic{code:"RUN004",start:span.0,end:span.1,message:"call depth limit"})}let mut slots=pool.pop().unwrap_or_else(||vec![None;m.slots.len()]);for(p,a)in args{slots[*p]=Some(get(&f.slots,*a)?);}stack.push(Frame{cleanup_ids:vec![],resume_ids:vec![],id:0,pc:*target,ip:0,slots,dest:*d,cleanups:vec![],resumes:vec![]});},_=>return Err(invalid())}continue;}
 match b.term.as_ref().ok_or_else(invalid)?{Term::Jump(t)=>{f.pc=*t;f.ip=0},Term::Branch(a,t,n)=>{f.pc=if get(&f.slots,*a)?==Value::Bool(true){*t}else{*n};f.ip=0},term=>{let value=match term{Term::Return=>None,Term::ReturnValue(a)=>Some(get(&f.slots,*a)?),_=>return Err(invalid())};let dest=f.dest;let mut slots=stack.pop().ok_or_else(invalid)?.slots;slots.fill(None);pool.push(slots);if let Some(parent)=stack.last_mut(){match(dest,value){(Some(d),Some(v))=>parent.slots[d]=Some(v),(None,None)=>{},_=>return Err(invalid())}}else{return Ok(())}}}}
}
#[derive(Clone)] enum Payload{Text(String),File(crate::resource::FileHandle),List(Vec<Value>),Single(Value),Wrap(String,Option<Value>),Record(Vec<(String,Value)>),Enum(String,Vec<Value>)}
impl Payload {fn list(&self)->R<&[Value]>{match self{Self::List(xs)=>Ok(xs),Self::Single(v)=>Ok(std::slice::from_ref(v)),_=>Err(invalid())}}}
struct ManagedHeap<const PROFILE:bool>{heap:crate::heap::GraphHeap<Payload>,stats:Profile,last_pressure:bool,last_resource:Option<crate::resource_accounting::Observation>,last_attempt:Option<crate::resource_accounting::Attempt>,last_failure:Option<crate::resource_accounting::AllocationFailure>}
impl<const PROFILE:bool> ManagedHeap<PROFILE>{fn new()->Self{Self{heap:crate::heap::GraphHeap::with_budget(accounting_object_limit(),accounting_byte_limit()),stats:Profile::default(),last_pressure:false,last_resource:None,last_attempt:None,last_failure:None}}fn collect(&mut self,roots:&[crate::heap::Handle])->R<()>{let t=PROFILE.then(std::time::Instant::now);if PROFILE {let (_,v,m,s)=self.heap.collect_profiled(roots).map_err(|_|invalid())?;self.stats.gc_validation_ns+=v;self.stats.gc_mark_ns+=m;self.stats.gc_sweep_ns+=s;}else{self.heap.collect(roots).map_err(|_|invalid())?;}if let Some(t)=t{self.stats.collections+=1;let ns=t.elapsed().as_nanos();self.stats.gc_ns+=ns;self.stats.gc_samples_ns.push(ns);}Ok(())}fn alloc(&mut self,p:Payload,roots:&mut Vec<crate::heap::Handle>,scan:impl FnOnce(&mut Vec<crate::heap::Handle>),observe:Option<&mut Vec<crate::safepoint_audit::Safepoint>>)->R<Value>{let observing=observe.is_some();self.last_failure=None;let timer=PROFILE.then(std::time::Instant::now);let gc_before=if PROFILE{self.stats.gc_ns}else{0};let edges=match &p{Payload::Text(_)|Payload::File(_)=>vec![],Payload::Single(v)=>handle(v).into_iter().collect(),Payload::List(xs)=>xs.iter().filter_map(handle).collect::<Vec<_>>(),Payload::Wrap(_,x)=>x.iter().filter_map(handle).collect(),Payload::Record(x)=>x.iter().filter_map(|(_,v)|handle(v)).collect(),Payload::Enum(k,x)=>{let _=k; x.iter().filter_map(handle).collect()}};let payload=match &p{Payload::Text(s)=>s.capacity(),Payload::File(f)=>if crate::resource::partitioned(){0}else{f.logical_bytes()},Payload::Single(_)=>0,Payload::List(xs)=>xs.capacity().saturating_mul(std::mem::size_of::<Value>()),Payload::Wrap(s,_)=>s.capacity(),Payload::Record(xs)=>xs.capacity().saturating_mul(std::mem::size_of::<(String,Value)>()).saturating_add(xs.iter().fold(0usize,|n,(s,_)|n.saturating_add(s.capacity()))),Payload::Enum(s,xs)=>s.capacity().saturating_add(xs.capacity().saturating_mul(std::mem::size_of::<Value>()))};self.last_pressure=!self.heap.fits(&edges,payload);if observing{self.last_attempt=Some(crate::resource_accounting::Attempt{request:crate::resource_accounting::Request{payload_bytes:payload,edge_capacity:edges.capacity()},edges:edges.clone(),pressure:self.last_pressure,before:self.heap.bytes(),after_collection:None,after:None,handle:None});}if self.last_pressure{let t=PROFILE.then(std::time::Instant::now);let capacity=roots.capacity();roots.clear();scan(roots);roots.extend(edges.iter().copied());if let Some(t)=t{self.stats.scan_ns+=t.elapsed().as_nanos();self.stats.root_scans+=1;if roots.capacity()>capacity{self.stats.root_growths+=1;}}self.collect_observed(roots,&edges,true,observe)?;}let edge_capacity=edges.capacity();let before=self.heap.bytes();if observing{self.last_attempt.as_mut().unwrap().after_collection=Some(before);}let capacity=observing&&!self.heap.fits(&edges,payload);let result=self.heap.alloc_value(edges,payload,p);if observing&&result.is_err(){self.last_failure=Some(if capacity{crate::resource_accounting::AllocationFailure::Capacity}else{crate::resource_accounting::AllocationFailure::Other});}if observing{let a=self.last_attempt.as_mut().unwrap();a.after=Some(self.heap.bytes());a.handle=result.as_ref().ok().copied();}let h=result.map_err(|_|error("RUN004","managed heap allocation failed"))?;if observing{self.last_resource=Some(crate::resource_accounting::Observation{payload_bytes:payload,edge_capacity,charge:self.heap.bytes()-before});}if PROFILE{let ns=timer.unwrap().elapsed().as_nanos();self.stats.allocation_samples_ns.push(ns);self.stats.alloc_ns+=ns.saturating_sub(self.stats.gc_ns-gc_before);self.stats.allocations+=1;self.stats.peak_bytes=self.stats.peak_bytes.max(self.heap.bytes());}Ok(Value::Managed(h))}fn collect_observed(&mut self,roots:&[crate::heap::Handle],temporary:&[crate::heap::Handle],pressure:bool,observe:Option<&mut Vec<crate::safepoint_audit::Safepoint>>)->R<()> {
 if let Some(events)=observe {let mut seen=HashSet::new();let mut work=roots.to_vec();let mut graph=vec![];while let Some(h)=work.pop(){if !seen.insert(h){continue}let p=self.heap.get_value(h).ok_or_else(invalid)?;let edges=payload_edges(p);work.extend(edges.iter().copied());graph.push((h,edges));}self.collect(roots)?;let survivors=graph.iter().filter_map(|(h,_)|self.heap.get_value(*h).map(|_|*h)).collect();events.push(crate::safepoint_audit::Safepoint{roots:roots.to_vec(),temporary:temporary.to_vec(),graph,survivors,pressure});Ok(())}else{self.collect(roots)}
}fn get(&self,v:Value)->R<&Payload>{self.heap.get_value(handle(&v).ok_or_else(invalid)?).ok_or_else(||error("RUN003","invalid managed reference"))}}
fn payload_edges(p:&Payload)->Vec<crate::heap::Handle>{match p{Payload::Text(_)|Payload::File(_)=>vec![],Payload::Single(v)=>handle(v).into_iter().collect(),Payload::List(xs)|Payload::Enum(_,xs)=>xs.iter().filter_map(handle).collect(),Payload::Wrap(_,x)=>x.iter().filter_map(handle).collect(),Payload::Record(xs)=>xs.iter().filter_map(|(_,v)|handle(v)).collect()}}
fn handle(v:&Value)->Option<crate::heap::Handle>{if let Value::Managed(h)=v{Some(*h)}else{None}}
struct Frame { cleanup_ids:Vec<usize>, resume_ids:Vec<usize>, id:usize, pc:usize, ip:usize, slots:Vec<Option<Value>>, dest:Option<usize>, cleanups:Vec<usize>, resumes:Vec<CleanupContinuation> }
use crate::cleanup_audit::{Lifecycle,LifecycleEvent,RuntimeLifecycleEvent};
fn lifecycle_event(trace:&mut Option<&mut Vec<crate::exceptional_machine::TraceStep>>,frame:usize,registration:usize,cleanup:usize,from:Option<Lifecycle>,to:Lifecycle,reason:Option<CleanupReason>){
 if let Some(s)=trace.as_deref_mut().and_then(|t|t.last_mut()){let ordinal=s.lifecycle_events.len();s.lifecycle_events.push(RuntimeLifecycleEvent{frame,registration,cleanup,ordinal,event:LifecycleEvent{sequence:s.sequence,site:InstructionSite{block:s.block,instruction:s.instruction},from,to,reason}});}
}
fn trace_terminal(trace:&mut Option<&mut Vec<crate::exceptional_machine::TraceStep>>,terminal:crate::exceptional_machine::PanicState){
 if let Some(t)=trace.as_deref_mut(){t.push(crate::exceptional_machine::TraceStep{sequence:t.len(),terminal:Some(terminal),return_transfer:None,payload_values:vec![],frame_ids:vec![],cleanup_ids:vec![],resume_ids:vec![],frame_handles:vec![],safepoints:vec![],allocations:vec![],allocation_attempts:vec![],ownership_events:vec![],resource_failure:None,allocation_failure:None,rollback:None,resource_events:vec![],lifecycle_events:vec![],frame_roots:vec![],block:0,instruction:0,depth:0,pending:false,active:vec![],continuations:vec![],managed_slots:vec![]});}
}
fn execute<W:Write,const PROFILE:bool>(m:&Mir,pc:usize,slots:Vec<Option<Value>>,out:&mut W,fuel:&mut usize,_depth:usize,profile:Option<&mut Profile>,adaptive:bool,cached:Option<&ExecutionMetadata>,mut trace:Option<&mut Vec<crate::exceptional_machine::TraceStep>>)->R<Option<Value>>{
 let mut next_cleanup_id=0usize;let mut next_frame_id=1usize;let mut heap=ManagedHeap::<PROFILE>::new();let mut stack=vec![Frame{cleanup_ids:vec![],resume_ids:vec![],id:0,pc,ip:0,slots,dest:None,cleanups:vec![],resumes:vec![]}];
 let get=|s:&[Option<Value>],i:usize|s[i].ok_or_else(invalid);
 let mut pending:Option<Diagnostic>=None;let owners=cleanup_owners(m,&mut 20_000_000usize)?;let mut free_slots:Vec<Vec<Option<Value>>>=Vec::new();
 let t=PROFILE.then(std::time::Instant::now);let owned;let metadata=match cached{Some(x)=>x,None=>{owned=ExecutionMetadata::new(m);&owned}};let managed=&metadata.managed;let live=&metadata.live;if let Some(t)=t{heap.stats.maps_ns=t.elapsed().as_nanos();heap.stats.precise=live.is_some();}let mut steps=0usize;let mut roots=Vec::new();let mut next_sweep=256usize;
 loop {
 if let Some(trace)=trace.as_deref_mut(){
   let f=stack.last().ok_or_else(invalid)?;
   let mut payload_values=vec![];
   for frame in &stack {for (ordinal,c) in frame.resumes.iter().enumerate(){if let CleanupReason::Return(Some(slot))|CleanupReason::ResultPropagation(slot)=c.reason {payload_values.push((frame.id,*frame.resume_ids.get(ordinal).ok_or_else(invalid)?,slot,get(&frame.slots,slot)?));}}}
   trace.push(crate::exceptional_machine::TraceStep{sequence:trace.len(),terminal:None,return_transfer:None,payload_values,frame_ids:stack.iter().map(|f|f.id).collect(),cleanup_ids:stack.iter().map(|f|f.cleanup_ids.clone()).collect(),resume_ids:stack.iter().map(|f|f.resume_ids.clone()).collect(),frame_handles:stack.iter().map(|f|managed.iter().filter_map(|&i|f.slots[i].as_ref().and_then(handle).map(|h|(i,h))).collect()).collect(),safepoints:vec![],allocations:vec![],allocation_attempts:vec![],ownership_events:vec![],resource_failure:None,allocation_failure:None,rollback:None,resource_events:vec![],lifecycle_events:vec![],frame_roots:stack.iter().map(|frame|managed.iter().copied().filter(|&i|matches!(frame.slots[i],Some(Value::Managed(_)))).collect()).collect(),block:f.pc,instruction:f.ip,depth:stack.len(),pending:pending.is_some(),active:f.cleanups.clone(),continuations:f.resumes.iter().map(|c|(c.cleanup_id,c.reason)).collect(),managed_slots:managed.iter().copied().filter(|&i|matches!(f.slots[i],Some(Value::Managed(_)))).collect()});
 }
 let step=(|| -> R<Option<Option<Value>>> {steps+=1;
 let sweep=live.is_some()&&steps==next_sweep;if steps==next_sweep{next_sweep+=if adaptive&&heap.heap.live()<128&&heap.heap.bytes()<1024*1024{512}else{256};}
 if sweep {
 let timer=PROFILE.then(std::time::Instant::now);
 if let Some(ins)=&live{let f=stack.last_mut().ok_or_else(invalid)?;if f.resumes.is_empty()&&pending.is_none(){let needed=&ins[f.pc][f.ip];for &i in managed{if matches!(f.slots[i],Some(Value::Managed(_)))&&needed.binary_search(&i).is_err(){f.slots[i]=None;}}}}
 if let Some(t)=timer{heap.stats.prune_ns+=t.elapsed().as_nanos();}
 let timer=PROFILE.then(std::time::Instant::now);let capacity=if PROFILE{roots.capacity()}else{0};roots.clear();for f in &stack{roots.extend(managed.iter().filter_map(|&i|f.slots[i].as_ref().and_then(handle)));}
 if let Some(t)=timer{heap.stats.scan_ns+=t.elapsed().as_nanos();heap.stats.root_scans+=1;if roots.capacity()>capacity{heap.stats.root_growths+=1;}}
 }if sweep{heap.collect_observed(&roots,&[],false,trace.as_deref_mut().and_then(|t|t.last_mut()).map(|s|&mut s.safepoints))?;}
 let stack_depth=stack.len();let (f,parents)=stack.split_last_mut().ok_or_else(invalid)?;let b=&m.blocks[f.pc];*fuel=fuel.checked_sub(1).ok_or_else(||error("RUN004","MIR fuel exhausted"))?;
 // Allocation only scans roots on exact heap pressure. Prospective payload edges are pinned by alloc.
 macro_rules! allocate { ($payload:expr) => {{
   let payload = $payload;
   let observed_edges = if trace.is_some() { payload_edges(&payload) } else { vec![] };
   if let Some(s)=trace.as_deref_mut().and_then(|t|t.last_mut()) {
       let ordinal=s.allocation_attempts.len();
       crate::resource_accounting::emit(s,f.id,ordinal,crate::resource_accounting::Ownership::Created);
   }
   let destination=if trace.is_some(){b.instructions.get(f.ip-1).and_then(|i|operands(i).1)}else{None};
   let before=destination.and_then(|d|f.slots[d]);
   let result = heap.alloc(payload,&mut roots,|roots|{
     // The current instruction has advanced ip, but has not committed its destination.
     if let Some(maps)=&live { if f.resumes.is_empty()&&pending.is_none(){let needed=&maps[f.pc][f.ip-1]; for &i in managed { if matches!(f.slots[i],Some(Value::Managed(_))) && needed.binary_search(&i).is_err(){f.slots[i]=None;} } }}
     for frame in parents.iter().chain(std::iter::once(&*f)) {
       roots.extend(managed.iter().filter_map(|&i|frame.slots[i].as_ref().and_then(handle)));
     }
   },trace.as_deref_mut().and_then(|t|t.last_mut()).map(|s|&mut s.safepoints));
   if let Some(s)=trace.as_deref_mut().and_then(|t|t.last_mut()) {
       let ordinal=s.allocation_attempts.len();
       let attempt=heap.last_attempt.take().ok_or_else(invalid)?;
       if attempt.pressure && attempt.after_collection.is_some(){
           crate::resource_accounting::emit(s,f.id,ordinal,crate::resource_accounting::Ownership::Protected);
       }
       s.allocation_attempts.push(attempt);
       if result.is_err(){s.allocation_failure=heap.last_failure;if let Some(d)=destination{s.rollback=Some(crate::resource_accounting::Rollback{destination:d,before,after:f.slots[d]});}}
       let disposition=match &result {Ok(Value::Managed(h))=>crate::resource_accounting::Ownership::Committed(*h),_=>crate::resource_accounting::Ownership::Aborted};
       crate::resource_accounting::emit(s,f.id,ordinal,disposition);
       if let Ok(Value::Managed(h))=&result {
           s.allocations.push(crate::heap_provenance::Allocation{handle:*h,edges:observed_edges,pressure:heap.last_pressure});
           s.resource_events.push(heap.last_resource.ok_or_else(invalid)?);
       }
   }
   result
 }}; }
 if let Some(i)=b.instructions.get(f.ip){f.ip+=1;match i{
 Inst::Builtin(d,op,a,span)=>{let args=a.iter().map(|i|get(&f.slots,*i)).collect::<R<Vec<_>>>()?;let diag=|code,message|Diagnostic{code,start:span.0,end:span.1,message};let limit=||diag("RUN004","builtin size limit");let text=|v|match heap.get(v)?{Payload::Text(s)=>Ok(s.as_str()),_=>Err(invalid())};let v=match (op.as_str(),args.as_slice()){
 ("abs",[Value::Int(x)])=>Value::Int(x.checked_abs().ok_or_else(||diag("RUN002","integer overflow"))?),
 ("min",[Value::Int(x),Value::Int(y)])=>Value::Int((*x).min(*y)),("max",[Value::Int(x),Value::Int(y)])=>Value::Int((*x).max(*y)),
 ("to_string",[x])=>{let s=match x{Value::Int(v)=>v.to_string(),Value::Bool(v)=>v.to_string(),Value::Decimal(v)=>v.to_string(),Value::Managed(_)=>text(*x)?.to_owned()};allocate!(Payload::Text(s))?},
 ("replace",[x,y,z])=>{let (s,from,to)=(text(*x)?,text(*y)?,text(*z)?);let mut out=String::new();let mut end=0;for (i,m) in s.match_indices(from){let piece=&s[end..i];if out.len().saturating_add(piece.len()).saturating_add(to.len())>1_048_576{return Err(limit())}out.push_str(piece);out.push_str(to);end=i+m.len();}if out.len().saturating_add(s.len()-end)>1_048_576{return Err(limit())}out.push_str(&s[end..]);allocate!(Payload::Text(out))?},
 ("len"|"length",[x])=>{let xs=heap.get(*x)?.list()?;Value::Int(xs.len() as i64)},
 ("push",[x,y])=>{let xs=heap.get(*x)?.list()?;if xs.len()>=10000{return Err(limit())}let mut ys=xs.to_vec();ys.push(*y);allocate!(Payload::List(ys))?},
 ("pop",[x])=>{let xs=heap.get(*x)?.list()?;let mut ys=xs.to_vec();ys.pop();allocate!(Payload::List(ys))?},_=>return Err(invalid())};f.slots[*d]=Some(v);},
 Inst::StringOp(d,op,a)=>{let Payload::Text(s)=heap.get(get(&f.slots,a[0])?)? else{return Err(invalid())};let v=match op.as_str(){"byte_length"=>Value::Int(s.len() as i64),"len"=>Value::Int(s.chars().count() as i64),"contains"=>{let Payload::Text(part)=heap.get(get(&f.slots,a[1])?)? else{return Err(invalid())};Value::Bool(s.contains(part))},"trim"=>{let text=s.trim().to_owned();allocate!(Payload::Text(text))?},_=>return Err(invalid())};f.slots[*d]=Some(v);},
 Inst::Text(d,s)=>f.slots[*d]=Some(allocate!(Payload::Text(s.clone()))?),
 Inst::FileOpen(d,a)|Inst::FileRead(d,a)=>{let v=get(&f.slots,*a)?;let (tag,payload)=match i{Inst::FileOpen(..)=>{let Payload::Text(path)=heap.get(v)? else{return Err(invalid())};match crate::resource::FileHandle::open_language(std::path::Path::new(path)){Ok(h)=>("Ok",Payload::File(h)),Err(_)=>("Err",Payload::Text("open failed".into()))}},_=>{let Payload::File(h)=heap.get(v)? else{return Err(invalid())};match h.read_text(){Ok(s)=>("Ok",Payload::Text(s)),Err(_)=>("Err",Payload::Text(if h.is_closed(){"resource closed"}else{"read failed"}.into()))}}};let v=allocate!(payload)?;let wrapped=allocate!(Payload::Wrap(tag.into(),Some(v)));if let Some(s)=trace.as_deref_mut().and_then(|t|t.last_mut()){if let Some(h)=handle(&v){let state=match &wrapped{Ok(Value::Managed(owner))=>crate::resource_accounting::Ownership::TransferredToObject{handle:h,owner:*owner},_=>crate::resource_accounting::Ownership::Released(h)};crate::resource_accounting::emit(s,f.id,0,state);}}f.slots[*d]=Some(wrapped?);},
 Inst::FileClose(a)=>{let Payload::File(h)=heap.get(get(&f.slots,*a)?)? else{return Err(invalid())};h.close();},
 Inst::FileClosed(d,a)=>{let Payload::File(h)=heap.get(get(&f.slots,*a)?)? else{return Err(invalid())};f.slots[*d]=Some(Value::Bool(h.is_closed()));},
 Inst::PushCleanup(t)=>{f.cleanups.push(*t);if trace.is_some(){f.cleanup_ids.push(next_cleanup_id);lifecycle_event(&mut trace,f.id,next_cleanup_id,*t,None,Lifecycle::Registered,None);next_cleanup_id+=1;}},Inst::RunCleanup(t)|Inst::RunCleanupExit(t,_)=>{if f.cleanups.pop()!=Some(*t){return Err(invalid())}let reason=match i{Inst::RunCleanupExit(_,r)=>*r,_=>CleanupReason::Normal};if trace.is_some(){let id=f.cleanup_ids.pop().ok_or_else(invalid)?;f.resume_ids.push(id);lifecycle_event(&mut trace,f.id,id,*t,Some(Lifecycle::Registered),Lifecycle::Executing,Some(reason));}f.resumes.push(CleanupContinuation{cleanup_id:*t,resume:Some(InstructionSite{block:f.pc,instruction:f.ip}),reason});f.pc=*t;f.ip=0;},Inst::PopCleanup=>return Err(invalid()),Inst::Assert(a,span)=>{if get(&f.slots,*a)?==Value::Bool(false){return Err(Diagnostic{code:"RUN006",start:span.0,end:span.1,message:"assertion failed"})}},Inst::Panic(span)=>return Err(Diagnostic{code:"RUN006",start:span.0,end:span.1,message:"explicit panic"}),Inst::Layout(..)=>{},Inst::Const(d,v)=>f.slots[*d]=Some(*v),Inst::Copy(d,a)=>{let v=get(&f.slots,*a)?;if let Value::Managed(_)=v{heap.get(v)?;}f.slots[*d]=Some(v)},
 Inst::Binary(d,op,a,b)=>{let v=eval(op,get(&f.slots,*a)?,get(&f.slots,*b)?)?;f.slots[*d]=Some(v)},
 Inst::BinaryAt(d,op,a,b,span)=>{let v=eval(op,get(&f.slots,*a)?,get(&f.slots,*b)?).map_err(|mut e|{e.start=span.0;e.end=span.1;e})?;f.slots[*d]=Some(v)},
 Inst::Print(a)=>{match get(&f.slots,*a)?{Value::Int(v)=>writeln!(out,"{v}"),Value::Bool(v)=>writeln!(out,"{v}"),Value::Decimal(v)=>writeln!(out,"{v}"),Value::Managed(h)=>{let Payload::Text(s)=heap.get(Value::Managed(h))? else{return Err(invalid())};writeln!(out,"{s}")}}.map_err(|_|error("RUN005","output failure"))?;},
 Inst::List(d,x)=>{let p=if let [a]=x.as_slice(){Payload::Single(get(&f.slots,*a)?)}else{Payload::List(x.iter().map(|a|get(&f.slots,*a)).collect::<R<Vec<_>>>()?)};f.slots[*d]=Some(allocate!(p)?);},
 Inst::Wrap(d,k,a)=>{let v=a.map(|a|get(&f.slots,a)).transpose()?;f.slots[*d]=Some(allocate!(Payload::Wrap(k.clone(),v))?);},
 Inst::Record(d,x)=>{let xs=x.iter().map(|(k,a)|Ok((k.clone(),get(&f.slots,*a)?))).collect::<R<Vec<_>>>()?;f.slots[*d]=Some(allocate!(Payload::Record(xs))?);},
 Inst::Enum(d,k,x)=>{let xs=x.iter().map(|a|get(&f.slots,*a)).collect::<R<Vec<_>>>()?;f.slots[*d]=Some(allocate!(Payload::Enum(k.clone(),xs))?);},
 Inst::Field(d,a,k)=>{let Payload::Record(xs)=heap.get(get(&f.slots,*a)?)? else{return Err(invalid())};let v=xs.iter().find(|(name,_)|name==k).map(|(_,v)|*v).ok_or_else(invalid)?;f.slots[*d]=Some(v);},
 Inst::IsOk(d,a)=>{let Payload::Wrap(k,_)=heap.get(get(&f.slots,*a)?)? else{return Err(invalid())};f.slots[*d]=Some(Value::Bool(k=="Ok"));},
 Inst::ResultValue(d,a,ok)=>{let Payload::Wrap(k,Some(v))=heap.get(get(&f.slots,*a)?)? else{return Err(invalid())};if k!=if *ok{"Ok"}else{"Err"}{return Err(invalid())}f.slots[*d]=Some(*v);},
 Inst::Index(d,a,b,span)=>{let Value::Int(i)=get(&f.slots,*b)? else{return Err(invalid())};let xs=heap.get(get(&f.slots,*a)?)?.list()?;let v=usize::try_from(i).ok().and_then(|i|xs.get(i)).copied().ok_or(Diagnostic{code:"RUN002",start:span.0,end:span.1,message:"index out of bounds"})?;f.slots[*d]=Some(v);},
 Inst::IsSome(d,a)=>{let Payload::Wrap(k,_)=heap.get(get(&f.slots,*a)?)? else{return Err(invalid())};f.slots[*d]=Some(Value::Bool(k=="Some"));},
 Inst::Unwrap(d,a)=>{let Payload::Wrap(k,Some(v))=heap.get(get(&f.slots,*a)?)? else{return Err(invalid())};if k!="Some"{return Err(invalid())}f.slots[*d]=Some(*v);},
 Inst::Invoke(d,target,args,span)=>{let mut slots=free_slots.pop().unwrap_or_else(||vec![None;m.slots.len()]);for(p,a)in args{let v=get(&f.slots,*a)?;if let Value::Managed(_)=v{heap.get(v)?;}slots[*p]=Some(v);}if stack_depth>=64{return Err(Diagnostic{code:"RUN004",start:span.0,end:span.1,message:"call depth limit"})}// Arguments are copied before pruning the suspended caller. The destination
 // is overwritten on return, so its previous value is not a root.
 if let Some(maps)=&live{if f.resumes.is_empty()&&pending.is_none(){let needed=&maps[f.pc][f.ip];for &i in managed{if matches!(f.slots[i],Some(Value::Managed(_)))&&needed.binary_search(&i).is_err(){f.slots[i]=None;}}}}
 stack.push(Frame{cleanup_ids:vec![],resume_ids:vec![],id:next_frame_id,pc:*target,ip:0,slots,dest:*d,cleanups:vec![],resumes:vec![]});next_frame_id+=1;return Ok(None);}
 }
 if let Some(s)=trace.as_deref_mut().and_then(|t|t.last_mut()) {
     if !s.allocation_attempts.is_empty(){
         if let Some(d)=operands(i).1 {
             if let Some(h)=f.slots[d].as_ref().and_then(handle){
                 let ordinal=s.allocation_attempts.len()-1;
                 if s.allocation_attempts[ordinal].handle==Some(h){
                     crate::resource_accounting::emit(s,f.id,ordinal,crate::resource_accounting::Ownership::Transferred{handle:h,destination:d});
                 }
             }
         }
     }
 }
 return Ok(None);}
 match b.term.as_ref().ok_or_else(invalid)?{Term::CleanupEnd=>{let c=f.resumes.pop().ok_or_else(invalid)?;if trace.is_some(){let id=f.resume_ids.pop().ok_or_else(invalid)?;lifecycle_event(&mut trace,f.id,id,c.cleanup_id,Some(Lifecycle::Executing),Lifecycle::Completed,Some(c.reason));}if owners[f.pc]!=Some(c.cleanup_id){return Err(invalid())}match (c.reason,c.resume){(CleanupReason::Unwind,None) if pending.is_some()=>return Ok(Some(None)),(CleanupReason::Unwind,_)|(_,None)=>return Err(invalid()),(_,Some(site))=>{if !crate::exceptional_machine::matches_resume(m,c.cleanup_id,site,c.reason){return Err(invalid())}f.pc=site.block;f.ip=site.instruction;}}},Term::Jump(t)=>{f.pc=*t;f.ip=0},Term::Branch(a,t,no)=>{f.pc=if get(&f.slots,*a)?==Value::Bool(true){*t}else{*no};f.ip=0},term=>{let value=match term{Term::Return=>None,Term::ReturnValue(a)=>Some(get(&f.slots,*a)?),_=>return Err(invalid())};if let Some(v @ Value::Managed(_))=value{heap.get(v)?;}let dest=f.dest;let source_id=f.id;let mut retired=stack.pop().ok_or_else(invalid)?.slots;retired.fill(None);free_slots.push(retired);if let Some(parent)=stack.last_mut(){match(dest,value){(Some(d),Some(v))=>{let before=parent.slots[d];parent.slots[d]=Some(v);if let Some(s)=trace.as_deref_mut().and_then(|t|t.last_mut()){s.return_transfer=Some((source_id,parent.id,d,before,get(&parent.slots,d)?));}},(None,None)=>{},_=>return Err(invalid())}}else{return Ok(Some(value))}}} Ok(None)})();
 match step {Ok(None)=>continue,Ok(Some(value)) if pending.is_none()=>{if let Some(p)=profile{p.maps_ns=heap.stats.maps_ns;p.precise=heap.stats.precise;p.gc_ns=heap.stats.gc_ns;p.gc_validation_ns=heap.stats.gc_validation_ns;p.gc_mark_ns=heap.stats.gc_mark_ns;p.gc_sweep_ns=heap.stats.gc_sweep_ns;p.collections=heap.stats.collections;p.allocations=heap.stats.allocations;p.peak_bytes=heap.stats.peak_bytes;p.root_scans=heap.stats.root_scans;p.scan_ns=heap.stats.scan_ns;p.prune_ns=heap.stats.prune_ns;p.alloc_ns=heap.stats.alloc_ns;p.root_growths=heap.stats.root_growths;p.steps=steps;p.gc_samples_ns=std::mem::take(&mut heap.stats.gc_samples_ns);p.allocation_samples_ns=std::mem::take(&mut heap.stats.allocation_samples_ns);}trace_terminal(&mut trace,crate::exceptional_machine::PanicState::Finished);return Ok(value)},Ok(Some(_))=>{},Err(e)=>{if pending.is_some()||!matches!(e.code,"RUN002"|"RUN006"){if pending.is_some()&&matches!(e.code,"RUN002"|"RUN006"){if trace.is_some(){for f in &stack{for (&id,&c) in f.cleanup_ids.iter().zip(&f.cleanups){lifecycle_event(&mut trace,f.id,id,c,Some(Lifecycle::Registered),Lifecycle::Aborted,None);}for (&id,c) in f.resume_ids.iter().zip(&f.resumes){lifecycle_event(&mut trace,f.id,id,c.cleanup_id,Some(Lifecycle::Executing),Lifecycle::Aborted,None);}}}trace_terminal(&mut trace,crate::exceptional_machine::PanicState::Aborted);}else {if trace.is_some(){for f in &stack{for (&id,&c) in f.cleanup_ids.iter().zip(&f.cleanups){lifecycle_event(&mut trace,f.id,id,c,Some(Lifecycle::Registered),Lifecycle::Aborted,None);}for (&id,c) in f.resume_ids.iter().zip(&f.resumes){lifecycle_event(&mut trace,f.id,id,c.cleanup_id,Some(Lifecycle::Executing),Lifecycle::Aborted,None);}}}if let Some(s)=trace.as_deref_mut().and_then(|t|t.last_mut()){s.resource_failure=Some(e.code);}}return Err(e)}pending=Some(e);}}
 // Retain the active frame and its slots while running its cleanup CFG.
 loop {if let Some(f)=stack.last_mut(){if trace.is_some(){for (&id,c) in f.resume_ids.iter().zip(&f.resumes){lifecycle_event(&mut trace,f.id,id,c.cleanup_id,Some(Lifecycle::Executing),Lifecycle::Interrupted,None);}}f.resumes.clear();f.resume_ids.clear();if let Some(t)=f.cleanups.pop(){if trace.is_some(){let id=f.cleanup_ids.pop().ok_or_else(invalid)?;f.resume_ids.push(id);lifecycle_event(&mut trace,f.id,id,t,Some(Lifecycle::Registered),Lifecycle::Executing,Some(CleanupReason::Unwind));}f.resumes.push(CleanupContinuation{cleanup_id:t,resume:None,reason:CleanupReason::Unwind});f.pc=t;f.ip=0;break;}stack.pop();}else{trace_terminal(&mut trace,crate::exceptional_machine::PanicState::Unhandled);return Err(pending.take().ok_or_else(invalid)?);}}
 }
}

#[cfg(test)]
mod lazy_pressure_tests {
 use super::*;
 #[test] fn exact_pressure_pins_prospective_edges(){
  let mut h=ManagedHeap::<true>::new();h.heap=crate::heap::GraphHeap::new(2);
  let mut roots=Vec::new();
  let keep=h.alloc(Payload::Text("keep".into()),&mut roots,|_|panic!("unexpected scan"),None).unwrap();
  h.alloc(Payload::Text("garbage".into()),&mut roots,|_|panic!("unexpected scan"),None).unwrap();
  let wrapped=h.alloc(Payload::List(vec![keep]),&mut roots,|_|{},None).unwrap();
  assert!(h.get(keep).is_ok());assert!(h.get(wrapped).is_ok());assert_eq!(h.stats.root_scans,1);assert_eq!(h.stats.collections,1);
 }
 #[test] fn observed_pressure_edges(){
  let mut h=ManagedHeap::<false>::new();h.heap=crate::heap::GraphHeap::new(2);
  let mut roots=vec![];let mut events=vec![];
  let keep=h.alloc(Payload::Text("keep".into()),&mut roots,|_|{},None).unwrap();
  h.alloc(Payload::Text("dead".into()),&mut roots,|_|{},None).unwrap();
  h.alloc(Payload::List(vec![keep]),&mut roots,|_|{},Some(&mut events)).unwrap();
  assert_eq!(events.len(),1);let e=&mut events[0];assert_eq!(e.temporary,vec![handle(&keep).unwrap()]);
  crate::safepoint_audit::verify_event(e,&[handle(&keep).unwrap()],&mut 1000).unwrap();e.roots.clear();assert!(crate::safepoint_audit::verify_event(e,&[handle(&keep).unwrap()],&mut 1000).is_err());
 }

}

/// Diagnostic-only general interpreter trace. Does not alter the GC policy.
pub fn run_exceptional_trace<W:Write>(m:&Mir,mut out:W,trace:&mut Vec<crate::exceptional_machine::TraceStep>)->R<()> {
    verify(m)?;
    trace.clear();
    let result=execute::<W,false>(m,0,vec![None;m.slots.len()],&mut out,&mut 100_000,1,None,false,None,Some(trace));

    result.map(|_|())
}

// Diagnostic ABI contract, mirrored from the frozen backend object fields.
#[allow(dead_code)]
struct AccountingObject {edges:Vec<crate::heap::Handle>,marked:bool,payload:usize,value:Payload}
pub(crate) fn accounting_layout()->crate::resource_accounting::Layout{crate::resource_accounting::Layout{object_bytes:std::mem::size_of::<AccountingObject>(),handle_bytes:std::mem::size_of::<crate::heap::Handle>(),byte_limit:accounting_byte_limit(),object_limit:accounting_object_limit()}}

fn accounting_byte_limit()->usize {
 #[cfg(test)] {if let Some(n)=TEST_BYTE_LIMIT.with(|x|x.get()){return n;}}
 crate::resource::managed_budget()
}
#[cfg(test)]
thread_local! {static TEST_BYTE_LIMIT:std::cell::Cell<Option<usize>>=const {std::cell::Cell::new(None)};}
#[cfg(test)]
thread_local! {static TEST_OBJECT_LIMIT:std::cell::Cell<usize>=const {std::cell::Cell::new(10000)};}
fn accounting_object_limit()->usize{
 #[cfg(test)] {TEST_OBJECT_LIMIT.with(|x|x.get())}
 #[cfg(not(test))] {10000}
}
#[cfg(test)]
#[test]
fn usc_actual_pressure_pair_removal(){
 struct Reset;impl Drop for Reset{fn drop(&mut self){TEST_OBJECT_LIMIT.with(|x|x.set(10000));}}
 TEST_OBJECT_LIMIT.with(|x|x.set(2));let _reset=Reset;
 let m=lower(b"fn main(){let dead=[0];let a=[42];let b=[a];print(b[0][0])}").unwrap();let mut t=vec![];let mut out=vec![];run_exceptional_trace(&m,&mut out,&mut t).unwrap();
 let r=crate::semantic_correspondence::audit(&m,&t,&out,2_000_000).unwrap();assert!(r.collections>0);
 let s=t.iter_mut().find(|s|s.allocations.iter().any(|a|a.pressure)).unwrap();s.allocations[0].pressure=false;s.safepoints.retain(|e|!e.pressure);
 assert!(crate::semantic_correspondence::audit(&m,&t,&out,2_000_000).is_err());
}

#[cfg(test)]
#[test]
fn tor_actual_allocation_rejection(){
 struct Reset;impl Drop for Reset{fn drop(&mut self){TEST_OBJECT_LIMIT.with(|x|x.set(10000));}}
 TEST_OBJECT_LIMIT.with(|x|x.set(1));let _reset=Reset;
 let m=lower(b"fn main(){let a=[42];let b=[a];print(b[0][0])}").unwrap();let mut t=vec![];let mut out=vec![];
 assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 let r=crate::resource_accounting::audit_runtime_attempts(&t,2_000_000).unwrap();assert_eq!(r.rejected,1);assert_eq!(r.committed,1);
 let s=t.last_mut().unwrap();let a=s.allocation_attempts.last_mut().unwrap();a.after=Some(a.after.unwrap()+1);
 assert!(crate::resource_accounting::audit_runtime_attempts(&t,2_000_000).is_err());
}

#[cfg(test)]
#[test]
fn olf_failure_correspondence(){
 struct Reset;impl Drop for Reset{fn drop(&mut self){TEST_OBJECT_LIMIT.with(|x|x.set(10000));}}
 TEST_OBJECT_LIMIT.with(|x|x.set(1));let _reset=Reset;
 let m=lower(b"fn main(){let a=[42];let b=[a];print(b[0][0])}").unwrap();let mut t=vec![];let mut out=vec![];
 assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 use crate::resource_accounting::{audit_failure,audit_runtime_attempts};
 assert_eq!(audit_failure(&m,&t,2_000_000).unwrap().rejected,1);
 let mut forged=t.clone();let s=forged.last_mut().unwrap();s.allocation_attempts.clear();s.safepoints.clear();assert!(audit_runtime_attempts(&forged,2_000_000).is_err());
 let mut forged=t.clone();forged.last_mut().unwrap().instruction=usize::MAX;assert!(audit_failure(&m,&forged,2_000_000).is_err());
 let mut forged=t.clone();forged.remove(0);for (i,s) in forged.iter_mut().enumerate(){s.sequence=i;}assert!(audit_failure(&m,&forged,2_000_000).is_err());
 let mut forged=t.clone();let s=forged.last_mut().unwrap();s.allocation_attempts[0].edges.clear();s.safepoints[0].temporary.clear();assert!(audit_failure(&m,&forged,2_000_000).is_err());
}

#[cfg(test)]
#[test]
fn roc_actual_abort(){
 struct Reset;impl Drop for Reset{fn drop(&mut self){TEST_OBJECT_LIMIT.with(|x|x.set(10000));}}
 TEST_OBJECT_LIMIT.with(|x|x.set(1));let _reset=Reset;
 let m=lower(b"fn main(){let a=[42];let b=[a];print(b[0][0])}").unwrap();let mut t=vec![];let mut out=vec![];
 assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 use crate::resource_accounting::{audit_failure_ownership,audit_failure,Ownership};
 assert_eq!(audit_failure_ownership(&m,&t,2_000_000).unwrap().rejected,1);
 assert_eq!(t.last().unwrap().ownership_events.last().unwrap().state,Ownership::Aborted);
 t.last_mut().unwrap().ownership_events.pop();audit_failure(&m,&t,2_000_000).unwrap();assert!(audit_failure_ownership(&m,&t,2_000_000).is_err());
}

#[cfg(test)]
#[test]
fn mac_cleanup_abort(){
 struct Reset;impl Drop for Reset{fn drop(&mut self){TEST_OBJECT_LIMIT.with(|x|x.set(10000));}}
 TEST_OBJECT_LIMIT.with(|x|x.set(1));let _reset=Reset;
 let m=lower(b"fn main(){defer{let a=[42];let b=[a];print(b[0][0])};panic(\"x\")}").unwrap();let mut t=vec![];let mut out=vec![];
 assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 assert!(t.last().unwrap().pending);assert!(t.last().unwrap().lifecycle_events.iter().any(|e|e.event.to==crate::cleanup_audit::Lifecycle::Aborted));
 crate::resource_accounting::audit_failure_ownership(&m,&t,2_000_000).unwrap();
 t.last_mut().unwrap().lifecycle_events.clear();assert!(crate::resource_accounting::audit_failure_ownership(&m,&t,2_000_000).is_err());
}

#[cfg(test)]
#[test]
fn mac_file_partial_rejection(){
 struct Reset;impl Drop for Reset{fn drop(&mut self){TEST_OBJECT_LIMIT.with(|x|x.set(10000));}}
 let _reset=Reset;
 let m=lower(b"fn f()->Result[Bool,String]{let p=\"Cargo.toml\";let h=file_open(p)?;print(p);file_close(h);return Ok(true)}\nfn main(){f()}").unwrap();
 crate::resource::with_read_root(std::path::Path::new("."),||{
 for limit in [1,2]{TEST_OBJECT_LIMIT.with(|x|x.set(limit));let mut t=vec![];let mut out=vec![];
 assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 let s=t.last().unwrap();assert_eq!(s.allocation_attempts.len(),limit);
 crate::resource_accounting::audit_failure_ownership(&m,&t,2_000_000).unwrap();
 if limit==2{assert!(s.ownership_events.iter().any(|e|matches!(e.state,crate::resource_accounting::Ownership::Released(_))));let mut forged=t.clone();let s=forged.last_mut().unwrap();s.ownership_events.retain(|e|!matches!(e.state,crate::resource_accounting::Ownership::Released(_)));for(i,e)in s.ownership_events.iter_mut().enumerate(){e.ordinal=i;}assert!(crate::resource_accounting::audit_failure_ownership(&m,&forged,2_000_000).is_err());}
 assert_eq!(crate::resource::FileHandle::open_count(),0);
 }
 }).unwrap();
}

#[cfg(test)]
#[test]
fn cfr_concrete_failure(){
 struct Reset;impl Drop for Reset{fn drop(&mut self){TEST_OBJECT_LIMIT.with(|x|x.set(10000));}}
 TEST_OBJECT_LIMIT.with(|x|x.set(1));let _reset=Reset;
 let m=lower(b"fn main(){let a=[42];let b=[a];print(b[0][0])}").unwrap();let mut t=vec![];let mut out=vec![];
 assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 let audit=|t:&[crate::exceptional_machine::TraceStep]|crate::semantic_correspondence::audit_concrete_failure(&m,t,&out,2_000_000);
 assert_eq!(audit(&t).unwrap().rejected,1);
 let mut forged=t.clone();forged.last_mut().unwrap().allocation_failure=Some(crate::resource_accounting::AllocationFailure::Other);
 assert!(crate::resource_accounting::audit_failure_ownership(&m,&forged,2_000_000).is_ok());assert!(audit(&forged).is_err());
 let mut forged=t.clone();let r=forged.last_mut().unwrap().rollback.as_mut().unwrap();r.before=Some(Value::Int(99));r.after=r.before;
 assert!(crate::resource_accounting::audit_failure_ownership(&m,&forged,2_000_000).is_ok());assert!(audit(&forged).is_err());
 assert!(matches!(crate::semantic_correspondence::audit_concrete_failure(&m,&t,&out,0),Err(crate::semantic_correspondence::Failure::BudgetExceeded(_))));
}

#[cfg(test)]
#[test]
fn cfr_cleanup_failure(){
 struct Reset;impl Drop for Reset{fn drop(&mut self){TEST_OBJECT_LIMIT.with(|x|x.set(10000));}}
 TEST_OBJECT_LIMIT.with(|x|x.set(1));let _reset=Reset;
 let m=lower(b"fn main(){defer{let a=[42];let b=[a];print(b[0][0])};panic(\"x\")}").unwrap();let mut t=vec![];let mut out=vec![];
 assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 assert_eq!(crate::semantic_correspondence::audit_concrete_failure(&m,&t,&out,2_000_000).unwrap().rejected,1);
}

#[cfg(test)]
#[test]
fn fcs_strict_failure(){
 struct Reset;impl Drop for Reset{fn drop(&mut self){TEST_OBJECT_LIMIT.with(|x|x.set(10000));}}
 TEST_OBJECT_LIMIT.with(|x|x.set(1));let _reset=Reset;
 let m=lower(b"fn main(){let a=[42];let b=[a];print(b[0][0])}").unwrap();let mut t=vec![];let mut out=vec![];
 assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 use crate::semantic_correspondence::{audit_failure_strict,Failure};
 let (r,left)=audit_failure_strict(&m,&t,&out,2_000_000).unwrap();assert_eq!(r.cause,Some(crate::resource_accounting::PressureCause::ObjectLimit));
 let used=2_000_000-left;assert!(audit_failure_strict(&m,&t,&out,used).is_ok());assert!(matches!(audit_failure_strict(&m,&t,&out,used-1),Err(Failure::BudgetExceeded(_))));
 let mut forged=t.clone();forged.last_mut().unwrap().allocation_attempts[0].request.payload_bytes+=1;
 assert!(crate::semantic_correspondence::audit_concrete_failure(&m,&forged,&out,2_000_000).is_ok());assert!(audit_failure_strict(&m,&forged,&out,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn fcs_pressure_causes(){
 use crate::resource_accounting::{Layout,Ledger,Request,PressureCause};
 let r=Request{payload_bytes:1,edge_capacity:0};
 for (objects,bytes,cause) in [(0,100,Some(PressureCause::ObjectLimit)),(1,0,Some(PressureCause::ByteLimit)),(0,0,Some(PressureCause::Both)),(1,100,None)]{
 let l=Ledger::new(Layout{object_bytes:1,handle_bytes:8,byte_limit:bytes,object_limit:objects});assert_eq!(l.pressure_cause(r).unwrap(),cause);
 }
}

#[cfg(test)]
struct FrsLimits;
#[cfg(test)]
impl FrsLimits {
 fn set(objects:usize,bytes:Option<usize>)->Self {TEST_OBJECT_LIMIT.with(|x|x.set(objects));TEST_BYTE_LIMIT.with(|x|x.set(bytes));Self}
}
#[cfg(test)]
impl Drop for FrsLimits {fn drop(&mut self){TEST_OBJECT_LIMIT.with(|x|x.set(10000));TEST_BYTE_LIMIT.with(|x|x.set(None));}}
#[cfg(test)]
#[test]
fn frs_runtime_byte_limits(){
 use crate::resource_accounting::PressureCause;
 let m=lower(b"fn main(){let a=[42];let b=[a];print(b[0][0])}").unwrap();
 for (objects,cause) in [(10000,PressureCause::ByteLimit),(1,PressureCause::Both)] {
  let _guard=FrsLimits::set(objects,Some(accounting_layout().object_bytes));
  let mut t=vec![];let mut out=vec![];
  assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
  let layout=accounting_layout();let (r,_)=crate::semantic_correspondence::audit_failure_configured(&m,&t,&out,layout,2_000_000).unwrap();
  assert_eq!(r.committed,1);assert_eq!(r.cause,Some(cause));
  let mut wrong=layout;wrong.byte_limit=usize::MAX;wrong.object_limit=10000;
  assert!(crate::semantic_correspondence::audit_failure_configured(&m,&t,&out,wrong,2_000_000).is_err());
 }
}
#[cfg(test)]
#[test]
fn frs_request_matrix(){
 let _guard=FrsLimits::set(0,None);
 for source in ["fn main(){print(\"abc\")}","fn main(){let a=[42];print(a[0])}","fn main(){let a=[1,2];print(a[0])}","fn f()->Result[Int,String]{return Ok(42)}\nfn main(){f()}"] {
  let m=lower(source.as_bytes()).unwrap();let mut t=vec![];let mut out=vec![];
  assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
  let audit=|t:&[crate::exceptional_machine::TraceStep]|crate::semantic_correspondence::audit_failure_strict(&m,t,&out,2_000_000);
  audit(&t).unwrap();
  for edge in [false,true]{let mut forged=t.clone();let a=&mut forged.last_mut().unwrap().allocation_attempts[0];if edge{a.request.edge_capacity+=1;}else{a.request.payload_bytes+=1;}assert!(crate::semantic_correspondence::audit_concrete_failure(&m,&forged,&out,2_000_000).is_ok());assert!(audit(&forged).is_err());}
 }
}
#[cfg(test)]
#[test]
fn frs_multiframe_cleanup(){
 let _guard=FrsLimits::set(1,None);
 let m=lower(b"fn f(){defer{let a=[42];let b=[a];print(b[0][0])};panic(\"x\")}\nfn main(){defer{print(1)};f()}").unwrap();let mut t=vec![];let mut out=vec![];
 assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 let s=t.last().unwrap();assert_eq!(s.depth,2);assert_eq!(s.lifecycle_events.iter().filter(|e|e.event.to==crate::cleanup_audit::Lifecycle::Aborted).count(),2);
 crate::semantic_correspondence::audit_failure_strict(&m,&t,&out,2_000_000).unwrap();
 let mut forged=t.clone();forged.last_mut().unwrap().lifecycle_events.pop();assert!(crate::semantic_correspondence::audit_failure_strict(&m,&forged,&out,2_000_000).is_err());
}

#[cfg(test)]
#[test]
fn slr_dead_alias(){
 let _guard=FrsLimits::set(2,None);
 let m=Mir{slots:vec![Type::String,Type::String,Type::String,Type::String,Type::List(Box::new(Type::String))],blocks:vec![Block{instructions:vec![Inst::Text(0,"a".into()),Inst::Copy(1,0),Inst::Text(2,"dead".into()),Inst::Text(3,"b".into()),Inst::List(4,vec![0,3])],term:Some(Term::Return)}]};
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 assert!(t.last().unwrap().frame_handles[0].iter().any(|x|x.0==0));assert!(!t.last().unwrap().frame_handles[0].iter().any(|x|x.0==1));
 crate::semantic_correspondence::audit_failure_strict(&m,&t,&out,2_000_000).unwrap();
 let mut forged=t.clone();forged[2].frame_handles[0].retain(|x|x.0!=0);
 assert!(crate::semantic_correspondence::audit_concrete_failure(&m,&forged,&out,2_000_000).is_ok());
 assert!(crate::semantic_correspondence::audit_failure_strict(&m,&forged,&out,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn slr_managed_wrap(){
 let _guard=FrsLimits::set(1,None);
 let m=lower(b"fn f()->Result[String,String]{return Ok(\"x\")}\nfn main(){f()}").unwrap();let mut t=vec![];let mut out=vec![];
 assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");assert_eq!(t.last().unwrap().allocation_attempts[0].edges.len(),1);
 crate::semantic_correspondence::audit_failure_strict(&m,&t,&out,2_000_000).unwrap();
}
#[cfg(test)]
#[test]
fn slr_pruned_destination(){
 let _guard=FrsLimits::set(10000,Some(accounting_layout().object_bytes+1));
 let m=Mir{slots:vec![Type::String],blocks:vec![Block{instructions:vec![Inst::Text(0,"a".into()),Inst::Text(0,"long".into())],term:Some(Term::Return)}]};
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 let rollback=t.last().unwrap().rollback.unwrap();assert!(matches!(rollback.before,Some(Value::Managed(_))));assert_eq!(rollback.after,None);
 crate::semantic_correspondence::audit_failure_strict(&m,&t,&out,2_000_000).unwrap();
 let mut forged=t.clone();forged.last_mut().unwrap().rollback.as_mut().unwrap().after=rollback.before;
 assert!(crate::semantic_correspondence::audit_failure_strict(&m,&forged,&out,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn slr_file_read_partial(){
 let _guard=FrsLimits::set(4,None);
 let m=lower(b"fn f()->Result[Bool,String]{let h=file_open(\"Cargo.toml\")?;defer{file_close(h)};let x=file_read(h)?;print(x);return Ok(true)}\nfn main(){f()}").unwrap();
 crate::resource::with_read_root(std::path::Path::new("."),||{
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 let s=t.last().unwrap();assert!(matches!(m.blocks[s.block].instructions[s.instruction],Inst::FileRead(..)));assert_eq!(s.allocation_attempts.len(),2);
 crate::resource_accounting::audit_failure_ownership(&m,&t,2_000_000).unwrap();
 assert!(s.ownership_events.iter().any(|e|matches!(e.state,crate::resource_accounting::Ownership::Released(_))));
 let mut forged=t.clone();let s=forged.last_mut().unwrap();s.ownership_events.retain(|e|!matches!(e.state,crate::resource_accounting::Ownership::Released(_)));for(i,e)in s.ownership_events.iter_mut().enumerate(){e.ordinal=i;}
 assert!(crate::resource_accounting::audit_failure_ownership(&m,&forged,2_000_000).is_err());assert_eq!(crate::resource::FileHandle::open_count(),0);
 }).unwrap();
}

#[cfg(test)]
#[test]
fn afc_coordinated_charge(){
 let _guard=FrsLimits::set(1,None);
 let m=lower(b"fn main(){let a=[42];let b=[a];print(b[0][0])}").unwrap();let mut t=vec![];let mut out=vec![];
 assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 use crate::semantic_correspondence::{audit_failure_adversarial,audit_concrete_failure,Failure};
 let layout=accounting_layout();let (_,left)=audit_failure_adversarial(&m,&t,&out,layout,2_000_000).unwrap();
 let used=2_000_000-left;assert!(audit_failure_adversarial(&m,&t,&out,layout,used).is_ok());assert!(matches!(audit_failure_adversarial(&m,&t,&out,layout,used-1),Err(Failure::BudgetExceeded(_))));
 let mut forged=t.clone();let first=forged.iter().position(|s|!s.allocation_attempts.is_empty()).unwrap();
 let a=&mut forged[first].allocation_attempts[0];a.request.payload_bytes+=1;*a.after.as_mut().unwrap()+=1;
 forged[first].resource_events[0].payload_bytes+=1;forged[first].resource_events[0].charge+=1;
 let a=&mut forged.last_mut().unwrap().allocation_attempts[0];a.before+=1;*a.after_collection.as_mut().unwrap()+=1;*a.after.as_mut().unwrap()+=1;
 assert!(audit_concrete_failure(&m,&forged,&out,2_000_000).is_ok());assert!(audit_failure_adversarial(&m,&forged,&out,layout,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn afc_coordinated_collection(){
 let _guard=FrsLimits::set(10000,Some(accounting_layout().object_bytes+1));
 let m=Mir{slots:vec![Type::String,Type::String],blocks:vec![Block{instructions:vec![Inst::Text(0,"a".into()),Inst::Text(1,"long".into())],term:Some(Term::Return)}]};
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 use crate::semantic_correspondence::{audit_failure_adversarial,audit_failure_strict};let layout=accounting_layout();
 audit_failure_adversarial(&m,&t,&out,layout,2_000_000).unwrap();
 let mut forged=t.clone();let h=forged[0].allocation_attempts[0].handle.unwrap();let bytes=forged[0].allocation_attempts[0].after.unwrap();
 let s=forged.last_mut().unwrap();let e=&mut s.safepoints[0];assert!(e.roots.is_empty());e.roots.push(h);e.graph.push((h,vec![]));e.survivors.push(h);
 s.allocation_attempts[0].after_collection=Some(bytes);s.allocation_attempts[0].after=Some(bytes);
 assert!(audit_failure_strict(&m,&forged,&out,2_000_000).is_ok());assert!(audit_failure_adversarial(&m,&forged,&out,layout,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn afc_premature_cut(){
 let m=Mir{slots:vec![Type::String],blocks:vec![Block{instructions:vec![Inst::Text(0,"a".into())],term:Some(Term::Return)}]};
 let mut t=vec![];let mut out=vec![];{let _guard=FrsLimits::set(0,None);assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");}
 let _guard=FrsLimits::set(10000,Some(accounting_layout().object_bytes+1));let layout=accounting_layout();
 let mut actual=vec![];let mut actual_out=vec![];run_exceptional_trace(&m,&mut actual_out,&mut actual).unwrap();
 use crate::semantic_correspondence::{audit_failure_adversarial,audit_concrete_failure};
 assert!(audit_failure_adversarial(&m,&t,&out,layout,2_000_000).is_err());
 t.last_mut().unwrap().allocation_attempts[0].request.payload_bytes+=1;
 assert!(audit_concrete_failure(&m,&t,&out,2_000_000).is_ok());assert!(audit_failure_adversarial(&m,&t,&out,layout,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn afc_infeasible_branch(){
 let _guard=FrsLimits::set(0,None);
 let mut m=Mir{slots:vec![Type::Bool,Type::String],blocks:vec![Block{instructions:vec![Inst::Const(0,Value::Bool(false))],term:Some(Term::Branch(0,1,2))},Block{instructions:vec![Inst::Text(1,"a".into())],term:Some(Term::Return)},Block{instructions:vec![Inst::Text(1,"a".into())],term:Some(Term::Return)}]};
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 use crate::semantic_correspondence::audit_failure_adversarial;let layout=accounting_layout();audit_failure_adversarial(&m,&t,&out,layout,2_000_000).unwrap();
 let mut forged=t.clone();forged.last_mut().unwrap().block=1;assert!(audit_failure_adversarial(&m,&forged,&out,layout,2_000_000).is_err());
 m.blocks[0].instructions[0]=Inst::Const(0,Value::Bool(true));
 assert!(audit_failure_adversarial(&m,&t,&out,layout,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn afc_scalar_destination_invalid(){
 for inst in [Inst::Text(0,"a".into()),Inst::List(0,vec![1]),Inst::Wrap(0,"Ok".into(),Some(1))]{
 let m=Mir{slots:vec![Type::Int,Type::Int],blocks:vec![Block{instructions:vec![Inst::Const(0,Value::Int(1)),Inst::Const(1,Value::Int(2)),inst],term:Some(Term::Return)}]};
 assert!(verify(&m).is_err());
 }
}
#[cfg(test)]
#[test]
fn afc_file_read_matrix(){
 let m=lower(b"fn f()->Result[Bool,String]{let h=file_open(\"Cargo.toml\")?;defer{file_close(h)};let x=file_read(h)?;print(x);return Ok(true)}\nfn main(){f()}").unwrap();
 for (limit,count) in [(3,1),(4,2)]{
 let _guard=FrsLimits::set(limit,None);
 crate::resource::with_read_root(std::path::Path::new("."),||{
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 let s=t.last().unwrap();assert!(matches!(m.blocks[s.block].instructions[s.instruction],Inst::FileRead(..)));assert_eq!(s.allocation_attempts.len(),count);
 assert!(s.allocation_attempts.last().unwrap().handle.is_none());assert!(s.allocation_attempts[..count-1].iter().all(|a|a.handle.is_some()));
 crate::resource_accounting::audit_failure_ownership(&m,&t,2_000_000).unwrap();
 assert_eq!(s.ownership_events.iter().filter(|e|matches!(e.state,crate::resource_accounting::Ownership::Released(_))).count(),count-1);
 assert_eq!(crate::resource::FileHandle::open_count(),0);
 }).unwrap();}
}
#[cfg(test)]
#[test]
fn afc_periodic_rollback(){
 let _guard=FrsLimits::set(10000,Some(accounting_layout().object_bytes+1));
 let mut instructions=vec![Inst::Text(0,"a".into())];for _ in 0..254{instructions.push(Inst::Const(1,Value::Int(0)));}instructions.push(Inst::Text(0,"long".into()));
 let m=Mir{slots:vec![Type::String,Type::Int],blocks:vec![Block{instructions,term:Some(Term::Return)}]};
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 let s=t.last().unwrap();assert_eq!(s.sequence,255);assert_eq!(s.safepoints.len(),2);assert!(!s.safepoints[0].pressure);assert!(s.safepoints[1].pressure);assert_eq!(s.rollback.unwrap().before,None);assert_eq!(s.rollback.unwrap().after,None);
 use crate::semantic_correspondence::audit_failure_adversarial;let layout=accounting_layout();audit_failure_adversarial(&m,&t,&out,layout,2_000_000).unwrap();
 let mut forged=t.clone();forged.last_mut().unwrap().rollback.as_mut().unwrap().before=Some(Value::Managed(t[0].allocation_attempts[0].handle.unwrap()));assert!(audit_failure_adversarial(&m,&forged,&out,layout,2_000_000).is_err());
}

#[cfg(test)]
#[test]
fn ifp_first_failure(){
 let _guard=FrsLimits::set(1,None);
 let m=Mir{slots:vec![Type::String,Type::List(Box::new(Type::String))],blocks:vec![Block{instructions:vec![Inst::Text(0,"a".into()),Inst::List(1,vec![0])],term:Some(Term::Return)}]};
 use crate::semantic_correspondence::{predict_first_failure,audit_failure_predicted,Failure};
 let layout=accounting_layout();let (p,_)=predict_first_failure(&m,layout,2_000_000).unwrap();let p=p.unwrap();
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 assert_eq!(p.sequence,t.len()-1);assert_eq!(p.committed,1);assert_eq!(p.cause,crate::resource_accounting::PressureCause::ObjectLimit);
 let (_,left)=audit_failure_predicted(&m,&t,&out,layout,2_000_000).unwrap();let used=2_000_000-left;
 assert!(audit_failure_predicted(&m,&t,&out,layout,used).is_ok());assert!(matches!(audit_failure_predicted(&m,&t,&out,layout,used-1),Err(Failure::BudgetExceeded(_))));
 let mut delayed=t.clone();delayed.push(t.last().unwrap().clone());assert!(audit_failure_predicted(&m,&delayed,&out,layout,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn ifp_collection_and_limits(){
 use crate::semantic_correspondence::predict_first_failure;
 let m=Mir{slots:vec![Type::String,Type::String],blocks:vec![Block{instructions:vec![Inst::Text(0,"a".into()),Inst::Text(1,"long".into())],term:Some(Term::Return)}]};
 let mut layout=accounting_layout();layout.object_limit=1;layout.byte_limit=usize::MAX;
 assert!(predict_first_failure(&m,layout,2_000_000).unwrap().0.is_none());
 layout.byte_limit=layout.object_bytes+1;let p=predict_first_failure(&m,layout,2_000_000).unwrap().0.unwrap();assert_eq!(p.sequence,1);assert_eq!(p.bytes,0);assert_eq!(p.cause,crate::resource_accounting::PressureCause::ByteLimit);
 layout.object_limit=0;let p=predict_first_failure(&m,layout,2_000_000).unwrap().0.unwrap();assert_eq!(p.sequence,0);assert_eq!(p.cause,crate::resource_accounting::PressureCause::ObjectLimit);
}
#[cfg(test)]
#[test]
fn ifp_unsupported_scope(){
 use crate::semantic_correspondence::{predict_first_failure,Failure};
 let m=lower(b"fn f(){print(1)}\nfn main(){f()}").unwrap();
 assert!(matches!(predict_first_failure(&m,accounting_layout(),2_000_000),Err(Failure::Unsupported(_))));
}

#[cfg(test)]
#[test]
fn cfp_branch_prediction(){
 let _guard=FrsLimits::set(0,None);
 let mut m=Mir{slots:vec![Type::Bool,Type::String],blocks:vec![Block{instructions:vec![Inst::Const(0,Value::Bool(false))],term:Some(Term::Branch(0,1,2))},Block{instructions:vec![Inst::Text(1,"a".into())],term:Some(Term::Return)},Block{instructions:vec![Inst::Text(1,"long".into())],term:Some(Term::Return)}]};
 use crate::semantic_correspondence::{predict_first_failure,audit_failure_predicted};let layout=accounting_layout();
 let p=predict_first_failure(&m,layout,2_000_000).unwrap().0.unwrap();assert_eq!((p.sequence,p.block,p.instruction),(2,2,0));
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");audit_failure_predicted(&m,&t,&out,layout,2_000_000).unwrap();
 m.blocks[0].instructions[0]=Inst::Const(0,Value::Bool(true));assert_eq!(predict_first_failure(&m,layout,2_000_000).unwrap().0.unwrap().block,1);assert!(audit_failure_predicted(&m,&t,&out,layout,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn cfp_loop_prediction(){
 let _guard=FrsLimits::set(1,None);
 let m=Mir{slots:vec![Type::Int,Type::Int,Type::Int,Type::Bool,Type::String,Type::List(Box::new(Type::String))],blocks:vec![Block{instructions:vec![Inst::Const(0,Value::Int(0)),Inst::Const(1,Value::Int(1)),Inst::Const(2,Value::Int(3))],term:Some(Term::Jump(1))},Block{instructions:vec![Inst::Text(4,"a".into()),Inst::Binary(0,"+".into(),0,1),Inst::Binary(3,"<".into(),0,2)],term:Some(Term::Branch(3,1,2))},Block{instructions:vec![Inst::List(5,vec![4])],term:Some(Term::Return)}]};
 use crate::semantic_correspondence::{predict_first_failure,audit_failure_predicted};let layout=accounting_layout();let p=predict_first_failure(&m,layout,2_000_000).unwrap().0.unwrap();assert_eq!((p.sequence,p.block,p.instruction,p.committed),(16,2,0,3));
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");audit_failure_predicted(&m,&t,&out,layout,2_000_000).unwrap();
}
#[cfg(test)]
#[test]
fn cfp_recipe_matrix(){
 use crate::semantic_correspondence::{predict_first_failure,audit_failure_predicted};
 for (ty,inst) in [(Type::List(Box::new(Type::String)),Inst::List(2,vec![0,0])),(Type::Result(Box::new(Type::String),Box::new(Type::String)),Inst::Wrap(2,"Ok".into(),Some(0))),(Type::Result(Box::new(Type::Int),Box::new(Type::String)),Inst::Wrap(2,"Ok".into(),Some(1)))]{
  let _guard=FrsLimits::set(1,None);
  let m=Mir{slots:vec![Type::String,Type::Int,ty],blocks:vec![Block{instructions:vec![Inst::Text(0,"a".into()),Inst::Const(1,Value::Int(42)),inst,Inst::Print(0)],term:Some(Term::Return)}]};
  let layout=accounting_layout();let p=predict_first_failure(&m,layout,2_000_000).unwrap().0.unwrap();assert_eq!(p.sequence,2);
  let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");audit_failure_predicted(&m,&t,&out,layout,2_000_000).unwrap();
 }
}
#[cfg(test)]
#[test]
fn cfp_periodic_and_both(){
 let _guard=FrsLimits::set(10000,Some(accounting_layout().object_bytes+1));
 let mut instructions=vec![Inst::Text(0,"a".into())];for _ in 0..254{instructions.push(Inst::Const(1,Value::Int(0)));}instructions.push(Inst::Text(0,"long".into()));
 let m=Mir{slots:vec![Type::String,Type::Int],blocks:vec![Block{instructions,term:Some(Term::Return)}]};
 use crate::semantic_correspondence::{predict_first_failure,audit_failure_predicted};let mut layout=accounting_layout();let p=predict_first_failure(&m,layout,2_000_000).unwrap().0.unwrap();assert_eq!((p.sequence,p.bytes),(255,0));
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");audit_failure_predicted(&m,&t,&out,layout,2_000_000).unwrap();
 layout.object_limit=0;layout.byte_limit=0;let p=predict_first_failure(&m,layout,2_000_000).unwrap().0.unwrap();assert_eq!(p.cause,crate::resource_accounting::PressureCause::Both);
}

#[cfg(test)]
#[test]
fn mfp_callee_failure(){
 let _guard=FrsLimits::set(1,None);
 let m=Mir{slots:vec![Type::String,Type::String,Type::List(Box::new(Type::String))],blocks:vec![Block{instructions:vec![Inst::Text(0,"a".into()),Inst::Invoke(None,1,vec![(1,0)],(0,0))],term:Some(Term::Return)},Block{instructions:vec![Inst::List(2,vec![1])],term:Some(Term::Return)}]};
 use crate::semantic_correspondence::{predict_multiframe_failure,audit_multiframe_failure};let layout=accounting_layout();let p=predict_multiframe_failure(&m,layout,2_000_000).unwrap().0.unwrap();assert_eq!((p.sequence,p.block,p.depth,p.frame_id,p.committed),(2,1,2,1,1));
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");audit_multiframe_failure(&m,&t,&out,layout,2_000_000).unwrap();
 let mut forged=t.clone();*forged.last_mut().unwrap().frame_ids.last_mut().unwrap()=99;assert!(audit_multiframe_failure(&m,&forged,&out,layout,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn mfp_suspended_caller(){
 let _guard=FrsLimits::set(1,None);
 let m=Mir{slots:vec![Type::String,Type::String],blocks:vec![Block{instructions:vec![Inst::Text(0,"a".into()),Inst::Invoke(None,1,vec![],(0,0)),Inst::Print(0)],term:Some(Term::Return)},Block{instructions:vec![Inst::Text(1,"b".into())],term:Some(Term::Return)}]};
 use crate::semantic_correspondence::{predict_multiframe_failure,audit_multiframe_failure};let layout=accounting_layout();let p=predict_multiframe_failure(&m,layout,2_000_000).unwrap().0.unwrap();assert_eq!((p.sequence,p.depth,p.committed),(2,2,1));
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");audit_multiframe_failure(&m,&t,&out,layout,2_000_000).unwrap();
}
#[cfg(test)]
#[test]
fn mfp_managed_return(){
 let _guard=FrsLimits::set(1,None);
 let m=Mir{slots:vec![Type::String,Type::String,Type::List(Box::new(Type::String))],blocks:vec![Block{instructions:vec![Inst::Invoke(Some(0),1,vec![],(0,0)),Inst::List(2,vec![0])],term:Some(Term::Return)},Block{instructions:vec![Inst::Text(1,"a".into())],term:Some(Term::ReturnValue(1))}]};
 use crate::semantic_correspondence::{predict_multiframe_failure,audit_multiframe_failure};let layout=accounting_layout();let p=predict_multiframe_failure(&m,layout,2_000_000).unwrap().0.unwrap();assert_eq!((p.sequence,p.depth,p.frame_id,p.committed),(3,1,0,1));
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");audit_multiframe_failure(&m,&t,&out,layout,2_000_000).unwrap();
}

#[cfg(test)]
#[test]
fn efp_cleanup_prediction(){
 let _guard=FrsLimits::set(1,None);
 for source in ["fn main(){defer{let a=[42];let b=[a];print(b[0][0])};panic(\"x\")}","fn main(){defer{let a=[42];let b=[a];print(b[0][0])}}"]{
 let m=lower(source.as_bytes()).unwrap();let layout=accounting_layout();
 use crate::semantic_correspondence::{predict_exceptional_failure,audit_exceptional_failure};
 let (p,_)=predict_exceptional_failure(&m,layout,2_000_000).unwrap();let p=p.unwrap();
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 assert_eq!(p.sequence,t.len()-1);assert_eq!(p.committed,1);assert!(!t.last().unwrap().continuations.is_empty());
 audit_exceptional_failure(&m,&t,&out,layout,2_000_000).unwrap();
 }
}
#[cfg(test)]
#[test]
fn efp_multiframe_abort(){
 let _guard=FrsLimits::set(1,None);
 let m=lower(b"fn f(){defer{let a=[42];let b=[a];print(b[0][0])};panic(\"x\")}\nfn main(){defer{print(1)};f()}").unwrap();
 use crate::semantic_correspondence::{predict_exceptional_failure,audit_exceptional_failure};
 let layout=accounting_layout();let p=predict_exceptional_failure(&m,layout,2_000_000).unwrap().0.unwrap();
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 assert_eq!(p.depth,2);assert_eq!(p.sequence,t.len()-1);
 let (_,left)=audit_exceptional_failure(&m,&t,&out,layout,2_000_000).unwrap();
 assert!(audit_exceptional_failure(&m,&t,&out,layout,2_000_000-left-1).is_err());
 t.last_mut().unwrap().lifecycle_events.pop();assert!(audit_exceptional_failure(&m,&t,&out,layout,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn efp_noncapacity_scope(){
 let m=lower(b"fn main(){panic(\"x\")}").unwrap();
 assert!(crate::semantic_correspondence::predict_exceptional_failure(&m,accounting_layout(),2_000_000).is_err());
}

#[cfg(test)]
#[test]
fn hsr_prior_pressure_rollback(){
 let _guard=FrsLimits::set(1,None);
 let m=Mir{slots:vec![Type::String,Type::String],blocks:vec![Block{instructions:vec![Inst::Text(0,"a".into()),Inst::Text(1,"b".into()),Inst::Text(0,"long".into()),Inst::Print(1)],term:Some(Term::Return)}]};
 let layout=accounting_layout();let mut t=vec![];let mut out=vec![];
 assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 assert!(t[1].safepoints.iter().any(|e|e.pressure));
 let rollback=t.last().unwrap().rollback.unwrap();assert_eq!((rollback.before,rollback.after),(None,None));
 use crate::semantic_correspondence::audit_exceptional_failure;
 audit_exceptional_failure(&m,&t,&out,layout,2_000_000).unwrap();
 let h=t[0].allocation_attempts[0].handle.unwrap();
 t.last_mut().unwrap().rollback=Some(crate::resource_accounting::Rollback{destination:0,before:Some(Value::Managed(h)),after:None});
 assert!(audit_exceptional_failure(&m,&t,&out,layout,2_000_000).is_err());
}
#[test]
fn eca_frame_history_and_budget(){
 let _guard=FrsLimits::set(1,None);
 let m=Mir{slots:vec![Type::String,Type::String,Type::List(Box::new(Type::String))],blocks:vec![Block{instructions:vec![Inst::Text(0,"a".into()),Inst::Invoke(None,1,vec![(1,0)],(0,0))],term:Some(Term::Return)},Block{instructions:vec![Inst::List(2,vec![1])],term:Some(Term::Return)}]};
 use crate::semantic_correspondence::audit_exceptional_failure;
 let layout=accounting_layout();let mut t=vec![];let mut out=vec![];
 assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 let (_,left)=audit_exceptional_failure(&m,&t,&out,layout,2_000_000).unwrap();
 let used=2_000_000-left;
 assert_eq!(audit_exceptional_failure(&m,&t,&out,layout,used).unwrap().1,0);
 assert!(audit_exceptional_failure(&m,&t,&out,layout,used-1).is_err());
 let mut forged=t.clone();for step in &mut forged{step.frame_ids[0]=99;}
 assert!(audit_exceptional_failure(&m,&forged,&out,layout,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn eca_repeated_invocation(){
 let _guard=FrsLimits::set(1,None);
 let m=Mir{slots:vec![Type::String,Type::String,Type::List(Box::new(Type::String))],blocks:vec![Block{instructions:vec![Inst::Invoke(None,1,vec![],(0,0)),Inst::Text(0,"a".into()),Inst::Invoke(None,2,vec![(1,0)],(0,0))],term:Some(Term::Return)},Block{instructions:vec![],term:Some(Term::Return)},Block{instructions:vec![Inst::List(2,vec![1])],term:Some(Term::Return)}]};
 use crate::semantic_correspondence::{predict_exceptional_failure,audit_exceptional_failure};
 let layout=accounting_layout();let p=predict_exceptional_failure(&m,layout,2_000_000).unwrap().0.unwrap();assert_eq!((p.frame_id,p.depth),(2,2));
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 audit_exceptional_failure(&m,&t,&out,layout,2_000_000).unwrap();
 assert!(t.iter().any(|s|s.frame_ids==vec![0,1]));assert_eq!(t.last().unwrap().frame_ids,vec![0,2]);
}

#[cfg(test)]
#[test]
fn cpi_managed_return_cleanup(){
 let _guard=FrsLimits::set(1,None);
 let m=lower(b"fn f()->String{defer{let a=[42];print(a[0])};return \"x\"}\nfn main(){let x=f();print(x)}").unwrap();
 let layout=accounting_layout();let mut t=vec![];let mut out=vec![];
 use crate::semantic_correspondence::{predict_exceptional_failure,audit_exceptional_failure};
 let p=predict_exceptional_failure(&m,layout,2_000_000).unwrap().0.unwrap();
 assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");assert_eq!(p.sequence,t.len()-1);
 let last=t.last().unwrap();let slot=last.continuations.iter().find_map(|&(_,r)|match r{CleanupReason::Return(Some(s))=>Some(s),_=>None}).unwrap();
 let h=last.frame_handles.last().unwrap().iter().find(|&&(s,_)|s==slot).unwrap().1;
 assert!(last.safepoints.iter().any(|e|e.pressure&&e.roots.contains(&h)&&e.survivors.contains(&h)));
 let (_,left)=audit_exceptional_failure(&m,&t,&out,layout,2_000_000).unwrap();let used=2_000_000-left;
 assert_eq!(audit_exceptional_failure(&m,&t,&out,layout,used).unwrap().1,0);
 assert!(audit_exceptional_failure(&m,&t,&out,layout,used-1).is_err());
 t.last_mut().unwrap().frame_handles.last_mut().unwrap().retain(|&(s,_)|s!=slot);
 assert!(audit_exceptional_failure(&m,&t,&out,layout,2_000_000).is_err());
}

#[cfg(test)]
#[test]
fn rca_recursive_unwind_capacity(){
 let _guard=FrsLimits::set(1,None);
 let m=lower(b"fn f(n:Int){defer{let a=[42];let b=[a];print(b[0][0])};if n>0{f(n-1)}else{panic(\"x\")}}\nfn main(){f(2)}").unwrap();
 use crate::semantic_correspondence::{predict_exceptional_failure,audit_exceptional_failure};
 let layout=accounting_layout();let p=predict_exceptional_failure(&m,layout,2_000_000).unwrap().0.unwrap();
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 assert_eq!((p.depth,p.frame_id,p.sequence),(4,3,t.len()-1));
 let last=t.last().unwrap();assert!(last.pending);assert_eq!(last.cleanup_ids[1],vec![0]);assert_eq!(last.cleanup_ids[2],vec![1]);assert_eq!(last.resume_ids[3],vec![2]);
 let (_,left)=audit_exceptional_failure(&m,&t,&out,layout,2_000_000).unwrap();let used=2_000_000-left;
 assert_eq!(audit_exceptional_failure(&m,&t,&out,layout,used).unwrap().1,0);
 assert!(audit_exceptional_failure(&m,&t,&out,layout,used-1).is_err());
 let mut forged=t.clone();for step in &mut forged{for ids in step.cleanup_ids.iter_mut().chain(&mut step.resume_ids){for id in ids{if *id==0{*id=1}else if *id==1{*id=0}}}for e in &mut step.lifecycle_events{if e.registration==0{e.registration=1}else if e.registration==1{e.registration=0}}}
 assert!(audit_exceptional_failure(&m,&forged,&out,layout,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn rca_recursive_managed_return(){
 let _guard=FrsLimits::set(1,None);
 let m=lower(b"fn f(n:Int,a:List[Int])->List[Int]{defer{let b=[42];print(b[0])};if n>0{return f(n-1,a)};return a}\nfn main(){let a=[42];let b=f(2,a);print(b[0])}").unwrap();
 use crate::semantic_correspondence::{predict_exceptional_failure,audit_exceptional_failure};
 let layout=accounting_layout();let p=predict_exceptional_failure(&m,layout,2_000_000).unwrap().0.unwrap();
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 assert_eq!((p.depth,p.frame_id,p.sequence),(4,3,t.len()-1));
 let last=t.last().unwrap();let slot=last.continuations.iter().find_map(|&(_,r)|match r{CleanupReason::Return(Some(s))=>Some(s),_=>None}).unwrap();
 let h=last.frame_handles[3].iter().find(|&&(s,_)|s==slot).unwrap().1;
 assert!(last.safepoints.iter().any(|e|e.pressure&&e.roots.contains(&h)&&e.survivors.contains(&h)));
 audit_exceptional_failure(&m,&t,&out,layout,2_000_000).unwrap();
 t.last_mut().unwrap().frame_handles[3].retain(|&(s,_)|s!=slot);
 assert!(audit_exceptional_failure(&m,&t,&out,layout,2_000_000).is_err());
}

#[cfg(test)]
#[test]
fn pva_scalar_payloads(){
 use crate::semantic_correspondence::audit;
 for (source,value) in [("fn f()->Int{defer{print(1)};return 42}\nfn main(){print(f())}",Value::Int(42)),("fn f()->Bool{defer{print(1)};return true}\nfn main(){print(f())}",Value::Bool(true))]{
  let m=lower(source.as_bytes()).unwrap();let mut t=vec![];let mut out=vec![];
  run_exceptional_trace(&m,&mut out,&mut t).unwrap();
  let report=audit(&m,&t,&out,2_000_000).unwrap();let used=2_000_000-report.remaining_budget;
  assert_eq!(audit(&m,&t,&out,used).unwrap().remaining_budget,0);assert!(audit(&m,&t,&out,used-1).is_err());
  assert!(t.iter().any(|s|s.payload_values.iter().any(|p|p.3==value)));
  for s in &mut t{for p in &mut s.payload_values{p.3=match value{Value::Int(_)=>Value::Int(43),_=>Value::Bool(false)};}}
  assert!(audit(&m,&t,&out,2_000_000).is_err());
 }
}
#[cfg(test)]
#[test]
fn pva_recursive_success(){
 use crate::semantic_correspondence::audit;
 let m=lower(b"fn f(n:Int,a:List[Int])->List[Int]{defer{print(n)};if n>0{return f(n-1,a)};return a}\nfn main(){let a=[42];let b=f(2,a);print(b[0])}").unwrap();
 let mut t=vec![];let mut out=vec![];run_exceptional_trace(&m,&mut out,&mut t).unwrap();
 audit(&m,&t,&out,2_000_000).unwrap();assert!(t.iter().any(|s|s.depth==4&&!s.payload_values.is_empty()));
 let step=t.iter_mut().find(|s|!s.payload_values.is_empty()).unwrap();step.payload_values[0].1+=1;
 assert!(audit(&m,&t,&out,2_000_000).is_err());
}

#[cfg(test)]
#[test]
fn rta_scalar_overwrite(){
 use crate::semantic_correspondence::audit;
 let m=Mir{slots:vec![Type::Int,Type::Int],blocks:vec![Block{instructions:vec![Inst::Const(0,Value::Int(7)),Inst::Invoke(Some(0),1,vec![],(0,0)),Inst::Print(0)],term:Some(Term::Return)},Block{instructions:vec![Inst::Const(1,Value::Int(42))],term:Some(Term::ReturnValue(1))}]};
 let mut t=vec![];let mut out=vec![];run_exceptional_trace(&m,&mut out,&mut t).unwrap();
 let r=audit(&m,&t,&out,2_000_000).unwrap();let used=2_000_000-r.remaining_budget;assert_eq!(audit(&m,&t,&out,used).unwrap().remaining_budget,0);assert!(audit(&m,&t,&out,used-1).is_err());
 let i=t.iter().position(|s|s.return_transfer.is_some()).unwrap();assert_eq!(t[i].return_transfer,Some((1,0,0,Some(Value::Int(7)),Value::Int(42))));
 for mutation in 0..5{let mut forged=t.clone();let e=forged[i].return_transfer.as_mut().unwrap();match mutation{0=>e.0+=1,1=>e.1+=1,2=>e.2+=1,3=>e.3=Some(Value::Int(8)),_=>e.4=Value::Int(43)}assert!(audit(&m,&forged,&out,2_000_000).is_err());}
}
#[cfg(test)]
#[test]
fn rta_recursive_scalar(){
 use crate::semantic_correspondence::audit;
 let m=lower(b"fn f(n:Int)->Int{defer{print(n)};if n>0{return f(n-1)};return 42}\nfn main(){print(f(2))}").unwrap();
 let mut t=vec![];let mut out=vec![];run_exceptional_trace(&m,&mut out,&mut t).unwrap();audit(&m,&t,&out,2_000_000).unwrap();assert_eq!(t.iter().filter(|s|s.return_transfer.is_some()).count(),3);
}
#[cfg(test)]
#[test]
fn rta_scalar_failure(){
 let _guard=FrsLimits::set(0,None);
 let m=lower(b"fn f()->Int{defer{let a=[42];print(a[0])};return 42}\nfn main(){print(f())}").unwrap();
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 use crate::semantic_correspondence::audit_exceptional_failure;
 let layout=accounting_layout();audit_exceptional_failure(&m,&t,&out,layout,2_000_000).unwrap();
 let s=t.iter_mut().find(|s|!s.payload_values.is_empty()).unwrap();s.payload_values[0].3=Value::Int(43);assert!(audit_exceptional_failure(&m,&t,&out,layout,2_000_000).is_err());
}

#[cfg(test)]
#[test]
fn nci_interrupted_return(){
 use crate::semantic_correspondence::audit;
 use crate::cleanup_audit::Lifecycle;
 let m=lower(b"fn f()->Int{defer{print(1)};defer{panic(\"x\")};return 42}\nfn main(){defer{print(9)};print(f())}").unwrap();
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN006");
 assert_eq!(out,b"1\n9\n");assert!(t.iter().any(|s|s.payload_values.iter().any(|p|p.3==Value::Int(42))));assert!(t.iter().all(|s|s.return_transfer.is_none()));
 let r=audit(&m,&t,&out,2_000_000).unwrap();assert_eq!(r.terminal,crate::exceptional_machine::PanicState::Unhandled);
 let used=2_000_000-r.remaining_budget;assert_eq!(audit(&m,&t,&out,used).unwrap().remaining_budget,0);assert!(audit(&m,&t,&out,used-1).is_err());
 let s=t.iter_mut().find(|s|s.lifecycle_events.iter().any(|e|e.event.to==Lifecycle::Interrupted)).unwrap();s.lifecycle_events.retain(|e|e.event.to!=Lifecycle::Interrupted);assert!(audit(&m,&t,&out,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn nci_nested_lifo(){
 use crate::semantic_correspondence::audit;
 let m=lower(b"fn main(){defer{defer{print(2)};print(3)};defer{print(4)};panic(\"x\")}").unwrap();
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN006");assert_eq!(out,b"4\n3\n2\n");audit(&m,&t,&out,2_000_000).unwrap();
 let s=t.iter_mut().find(|s|s.resume_ids.iter().any(|v|v.len()>1)).unwrap();let ids=s.resume_ids.iter_mut().find(|v|v.len()>1).unwrap();ids.swap(0,1);assert!(audit(&m,&t,&out,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn nci_nested_double_panic(){
 use crate::semantic_correspondence::audit;
 use crate::cleanup_audit::Lifecycle;
 let m=lower(b"fn main(){defer{print(1)};defer{defer{panic(\"y\")};print(3)};panic(\"x\")}").unwrap();
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN006");assert_eq!(out,b"3\n");assert_eq!(audit(&m,&t,&out,2_000_000).unwrap().terminal,crate::exceptional_machine::PanicState::Aborted);
 let s=t.iter_mut().find(|s|s.lifecycle_events.iter().any(|e|e.event.to==Lifecycle::Aborted)).unwrap();s.lifecycle_events.pop();assert!(audit(&m,&t,&out,2_000_000).is_err());
}

#[cfg(test)]
#[test]
fn ich_periodic_pressure_history(){
 let _guard=FrsLimits::set(10000,Some(accounting_layout().object_bytes+1));
 let mut instructions=vec![Inst::Text(0,"a".into())];for _ in 0..254{instructions.push(Inst::Const(1,Value::Int(0)));}instructions.push(Inst::Text(0,"long".into()));
 let m=Mir{slots:vec![Type::String,Type::Int],blocks:vec![Block{instructions,term:Some(Term::Return)}]};
 use crate::semantic_correspondence::{predict_collection_history,audit_collection_failure};let layout=accounting_layout();
 let (p,h,_)=predict_collection_history(&m,layout,2_000_000).unwrap();assert_eq!(p.unwrap().sequence,255);assert_eq!(h.iter().map(|e|(e.sequence,e.pressure)).collect::<Vec<_>>(),vec![(255,false),(255,true)]);
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");
 let (_,left)=audit_collection_failure(&m,&t,&out,layout,2_000_000).unwrap();let used=2_000_000-left;assert_eq!(audit_collection_failure(&m,&t,&out,layout,used).unwrap().1,0);assert!(audit_collection_failure(&m,&t,&out,layout,used-1).is_err());
 let mut forged=t.clone();forged.last_mut().unwrap().safepoints.remove(0);assert!(audit_collection_failure(&m,&forged,&out,layout,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn ich_pressure_history(){
 let _guard=FrsLimits::set(1,None);
 let m=Mir{slots:vec![Type::String,Type::String],blocks:vec![Block{instructions:vec![Inst::Text(0,"a".into()),Inst::Text(1,"b".into()),Inst::Text(0,"long".into()),Inst::Print(1)],term:Some(Term::Return)}]};
 use crate::semantic_correspondence::{predict_collection_history,audit_collection_failure};let layout=accounting_layout();let (_,h,_)=predict_collection_history(&m,layout,2_000_000).unwrap();assert_eq!(h.len(),2);assert_eq!(h[0].survivors,Vec::<usize>::new());assert_eq!(h[1].survivors,vec![1]);
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");audit_collection_failure(&m,&t,&out,layout,2_000_000).unwrap();
 let mut forged=t.clone();forged.last_mut().unwrap().safepoints[0].survivors.clear();assert!(audit_collection_failure(&m,&forged,&out,layout,2_000_000).is_err());
}

#[cfg(test)]
#[test]
fn hda_retained_destination(){
 use crate::semantic_correspondence::audit_historical_success;
 let m=Mir{slots:vec![Type::String,Type::String],blocks:vec![Block{instructions:vec![Inst::Text(0,"old".into()),Inst::Invoke(Some(0),1,vec![],(0,0)),Inst::Print(0)],term:Some(Term::Return)},Block{instructions:vec![Inst::Text(1,"new".into())],term:Some(Term::ReturnValue(1))}]};
 let mut t=vec![];let mut out=vec![];run_exceptional_trace(&m,&mut out,&mut t).unwrap();let layout=accounting_layout();
 let r=audit_historical_success(&m,&t,&out,layout,2_000_000).unwrap();let used=2_000_000-r.remaining_budget;
 assert_eq!(audit_historical_success(&m,&t,&out,layout,used).unwrap().remaining_budget,0);assert!(audit_historical_success(&m,&t,&out,layout,used-1).is_err());
 let old=t[0].allocations[0].handle;let e=t.iter_mut().find_map(|s|s.return_transfer.as_mut()).unwrap();
 // The destination is live at the resume site (Print), so the old value is retained.
 assert_eq!(e.3,Some(Value::Managed(old)));e.3=None;
 assert!(audit_historical_success(&m,&t,&out,layout,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn hda_dead_destination(){
 use crate::semantic_correspondence::audit_historical_success;
 let m=Mir{slots:vec![Type::String,Type::String],blocks:vec![Block{instructions:vec![Inst::Text(0,"old".into()),Inst::Invoke(Some(0),1,vec![],(0,0))],term:Some(Term::Return)},Block{instructions:vec![Inst::Text(1,"new".into())],term:Some(Term::ReturnValue(1))}]};
 let mut t=vec![];let mut out=vec![];run_exceptional_trace(&m,&mut out,&mut t).unwrap();let layout=accounting_layout();audit_historical_success(&m,&t,&out,layout,2_000_000).unwrap();
 let old=t[0].allocations[0].handle;let e=t.iter_mut().find_map(|s|s.return_transfer.as_mut()).unwrap();assert_eq!(e.3,None);e.3=Some(Value::Managed(old));assert!(audit_historical_success(&m,&t,&out,layout,2_000_000).is_err());
}

#[cfg(test)]
#[test]
fn aca_recursive_identity_and_payload(){
 use crate::semantic_correspondence::audit_historical_success;
 let m=lower(b"fn f(n:Int,a:List[Int])->List[Int]{defer{print(n)};if n>0{return f(n-1,a)};return a}\nfn main(){let a=[42];let b=f(2,a);print(b[0])}").unwrap();
 let mut t=vec![];let mut out=vec![];run_exceptional_trace(&m,&mut out,&mut t).unwrap();let layout=accounting_layout();
 let r=audit_historical_success(&m,&t,&out,layout,2_000_000).unwrap();let used=2_000_000-r.remaining_budget;
 assert_eq!(audit_historical_success(&m,&t,&out,layout,used).unwrap().remaining_budget,0);assert!(audit_historical_success(&m,&t,&out,layout,used-1).is_err());
 let mut forged=t.clone();for s in &mut forged{for f in &mut s.frame_ids{*f+=10;}for e in &mut s.lifecycle_events{e.frame+=10;e.registration+=10;}for ids in s.cleanup_ids.iter_mut().chain(&mut s.resume_ids){for id in ids{*id+=10;}}for p in &mut s.payload_values{p.0+=10;p.1+=10;}if let Some(e)=s.return_transfer.as_mut(){e.0+=10;e.1+=10;}}
 assert!(audit_historical_success(&m,&forged,&out,layout,2_000_000).is_err());
 let mut forged=t.clone();for s in &mut forged{for p in &mut s.payload_values{p.3=Value::Int(43);}if let Some(e)=s.return_transfer.as_mut(){e.4=Value::Int(43);}}
 assert!(audit_historical_success(&m,&forged,&out,layout,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn aca_successful_collection_history(){
 use crate::semantic_correspondence::{audit_historical_success,predict_collection_history};
 let _guard=FrsLimits::set(1,None);
 let mut instructions=vec![Inst::Text(2,"a".into()),Inst::Text(0,"b".into())];for _ in 0..254{instructions.push(Inst::Const(1,Value::Int(0)));}instructions.push(Inst::Print(0));
 let m=Mir{slots:vec![Type::String,Type::Int,Type::String],blocks:vec![Block{instructions,term:Some(Term::Return)}]};
 let layout=accounting_layout();let (p,h,_)=predict_collection_history(&m,layout,2_000_000).unwrap();assert!(p.is_none());assert_eq!(h.iter().map(|e|(e.sequence,e.pressure)).collect::<Vec<_>>(),vec![(1,true),(255,false)]);
 let mut t=vec![];let mut out=vec![];run_exceptional_trace(&m,&mut out,&mut t).unwrap();audit_historical_success(&m,&t,&out,layout,2_000_000).unwrap();
 let mut forged=t.clone();let e=&mut forged[255].safepoints[0];e.roots.clear();e.survivors.clear();e.graph.clear();assert!(audit_historical_success(&m,&forged,&out,layout,2_000_000).is_err());
 let mut forged=t.clone();let e=&mut forged[255].safepoints[0];let h=e.survivors[0];e.survivors.push(h);assert!(audit_historical_success(&m,&forged,&out,layout,2_000_000).is_err());
 let mut forged=t.clone();forged.last_mut().unwrap().terminal=Some(crate::exceptional_machine::PanicState::Aborted);assert!(audit_historical_success(&m,&forged,&out,layout,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn aca_coordinated_resource_history(){
 use crate::semantic_correspondence::audit_collection_failure;
 let _guard=FrsLimits::set(1,None);
 let m=lower(b"fn main(){let a=[42];let b=[a];print(b[0][0])}").unwrap();let mut t=vec![];let mut out=vec![];
 assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");let layout=accounting_layout();audit_collection_failure(&m,&t,&out,layout,2_000_000).unwrap();
 let mut forged=t.clone();let first=forged.iter().position(|s|!s.allocation_attempts.is_empty()).unwrap();let a=&mut forged[first].allocation_attempts[0];a.request.payload_bytes+=1;*a.after.as_mut().unwrap()+=1;
 forged[first].resource_events[0].payload_bytes+=1;forged[first].resource_events[0].charge+=1;
 let a=&mut forged.last_mut().unwrap().allocation_attempts[0];a.before+=1;*a.after_collection.as_mut().unwrap()+=1;*a.after.as_mut().unwrap()+=1;
 assert!(audit_collection_failure(&m,&forged,&out,layout,2_000_000).is_err());
}

#[cfg(test)]
#[test]
fn dlc_recursive_conservation(){
 use crate::cleanup_audit::dlc_check;
 let m=lower(b"fn f(n:Int,a:List[Int])->List[Int]{defer{print(n)};if n>0{return f(n-1,a)};return a}\nfn main(){let a=[42];let b=f(2,a);print(b[0])}").unwrap();
 let mut t=vec![];let mut out=vec![];run_exceptional_trace(&m,&mut out,&mut t).unwrap();
 let left=dlc_check(&m,&t,&out,2_000_000).unwrap();let used=2_000_000-left;
 assert_eq!(dlc_check(&m,&t,&out,used).unwrap(),0);assert!(dlc_check(&m,&t,&out,used-1).is_err());
 let mut forged=t.clone();for s in &mut forged{for ids in s.cleanup_ids.iter_mut().chain(&mut s.resume_ids){for id in ids{*id+=10;}}for e in &mut s.lifecycle_events{e.registration+=10;}}
 assert!(dlc_check(&m,&forged,&out,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn dlc_interruption_and_abort(){
 use crate::cleanup_audit::{dlc_check,Lifecycle};
 for (source,state) in [("fn f()->Int{defer{print(1)};defer{panic(\"x\")};return 42}\nfn main(){defer{print(9)};print(f())}",Lifecycle::Interrupted),("fn main(){defer{print(1)};defer{defer{panic(\"y\")};print(3)};panic(\"x\")}",Lifecycle::Aborted)]{
  let m=lower(source.as_bytes()).unwrap();let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN006");
  dlc_check(&m,&t,&out,2_000_000).unwrap();
  let mut forged=t.clone();let s=forged.iter_mut().find(|s|s.lifecycle_events.iter().any(|e|e.event.to==state)).unwrap();let mut e=s.lifecycle_events.iter().find(|e|e.event.to==state).unwrap().clone();e.ordinal=s.lifecycle_events.len();s.lifecycle_events.push(e);
  assert!(dlc_check(&m,&forged,&out,2_000_000).is_err());
 }
}

#[cfg(test)]
#[test]
fn rrf_fallback_pressure(){
 use crate::semantic_correspondence::rrf_fallback_check;
 let _guard=FrsLimits::set(2,None);
 let mut instructions=vec![Inst::Text(0,"a".into()),Inst::Text(0,"b".into())];
 for _ in 0..254{instructions.push(Inst::Const(2,Value::Int(0)));}
 instructions.extend([Inst::Text(1,"c".into()),Inst::Print(0),Inst::Print(1)]);
 let m=Mir{slots:vec![Type::String,Type::String,Type::Int],blocks:vec![Block{instructions,term:Some(Term::Return)}]};verify(&m).unwrap();
 let metadata=ExecutionMetadata{managed:vec![0,1],live:None};let mut t=vec![];let mut out=vec![];
 execute::<_,false>(&m,0,vec![None;m.slots.len()],&mut out,&mut 100_000,1,None,false,Some(&metadata),Some(&mut t)).unwrap();
 assert_eq!(t.iter().flat_map(|s|s.safepoints.iter()).count(),1);assert!(t[256].safepoints[0].pressure);
 let left=rrf_fallback_check(&m,&t,&out,2_000_000).unwrap();let used=2_000_000-left;
 assert_eq!(rrf_fallback_check(&m,&t,&out,used).unwrap(),0);assert!(rrf_fallback_check(&m,&t,&out,used-1).is_err());
 let mut forged=t.clone();let e=&mut forged[256].safepoints[0];e.roots.clear();e.graph.clear();e.survivors.clear();assert!(rrf_fallback_check(&m,&forged,&out,2_000_000).is_err());
 let mut forged=t.clone();forged[256].safepoints[0].survivors.clear();assert!(rrf_fallback_check(&m,&forged,&out,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn rrf_root_map_budget(){
 let n=1600;let mut instructions=Vec::new();for i in 0..n{instructions.push(Inst::Text(i,"x".into()));}for i in 0..n{instructions.push(Inst::Print(i));}
 let m=Mir{slots:vec![Type::String;n],blocks:vec![Block{instructions,term:Some(Term::Return)}]};
 assert!(root_maps(&m).is_none());assert!(ExecutionMetadata::new(&m).live.is_none());
}

#[cfg(test)]
#[test]
fn frc_fallback_natural_graph(){
 use crate::semantic_correspondence::frc_fallback_check;
 let _guard=FrsLimits::set(4,None);
 let list=Type::List(Box::new(Type::String));let nested=Type::List(Box::new(list.clone()));
 let mut slots=vec![Type::String,list,nested.clone(),nested];slots.extend(vec![Type::Int;1600]);
 let mut instructions=Vec::new();for i in 4..slots.len(){instructions.push(Inst::Const(i,Value::Int(1)));}
 instructions.extend([Inst::Text(0,"dead".into()),Inst::Text(0,"leaf".into()),Inst::List(1,vec![0]),Inst::List(2,vec![1]),Inst::List(3,vec![1])]);
 for i in 4..slots.len(){instructions.push(Inst::Print(i));}
 let m=Mir{slots,blocks:vec![Block{instructions,term:Some(Term::Return)}]};verify(&m).unwrap();assert!(ExecutionMetadata::new(&m).live.is_none());
 let mut t=vec![];let mut out=vec![];run_exceptional_trace(&m,&mut out,&mut t).unwrap();
 assert_eq!(t.iter().map(|s|s.safepoints.len()).sum::<usize>(),1);
 let index=1604;let e=&t[index].safepoints[0];assert!(e.pressure);assert_eq!(e.survivors.len(),3);assert_eq!(e.temporary.len(),1);
 let leaf=t[1601].allocations[0].handle;let middle=t[1602].allocations[0].handle;let top=t[1603].allocations[0].handle;
 assert!(e.graph.contains(&(top,vec![middle])));assert!(e.graph.contains(&(middle,vec![leaf])));assert!(e.survivors.contains(&leaf));
 frc_fallback_check(&m,&t,&out,20_000_000).unwrap();
 let mut forged=t.clone();let e=&mut forged[index].safepoints[0];e.graph.iter_mut().find(|(h,_)|*h==middle).unwrap().1.clear();assert!(frc_fallback_check(&m,&forged,&out,20_000_000).is_err());
 let mut forged=t.clone();let e=&mut forged[index].safepoints[0];e.roots.retain(|h|*h!=leaf);e.survivors.retain(|h|*h!=leaf);e.graph.retain(|(h,_)|*h!=leaf);assert!(frc_fallback_check(&m,&forged,&out,20_000_000).is_err());
}
#[cfg(test)]
#[test]
fn frc_fallback_reject_precise(){
 use crate::semantic_correspondence::{frc_fallback_check,rrf_fallback_check};
 let m=lower(b"fn main(){print(\"x\")}").unwrap();assert!(ExecutionMetadata::new(&m).live.is_some());
 let metadata=ExecutionMetadata{managed:m.slots.iter().enumerate().filter_map(|(i,t)|if matches!(t,Type::String){Some(i)}else{None}).collect(),live:None};
 let mut t=vec![];let mut out=vec![];execute::<_,false>(&m,0,vec![None;m.slots.len()],&mut out,&mut 100_000,1,None,false,Some(&metadata),Some(&mut t)).unwrap();
 rrf_fallback_check(&m,&t,&out,2_000_000).unwrap();assert!(frc_fallback_check(&m,&t,&out,2_000_000).is_err());
}

#[cfg(test)]
#[test]
fn pac_fallback_exact_request(){
 use crate::semantic_correspondence::pac_fallback_check;
 let m=Mir{slots:vec![Type::String,Type::List(Box::new(Type::String)),Type::List(Box::new(Type::String))],blocks:vec![Block{instructions:vec![Inst::Text(0,"ab".into()),Inst::List(1,vec![0]),Inst::List(2,vec![0,0])],term:Some(Term::Return)}]};
 verify(&m).unwrap();let metadata=ExecutionMetadata{managed:vec![0,1,2],live:None};let mut t=vec![];let mut out=vec![];
 execute::<_,false>(&m,0,vec![None;m.slots.len()],&mut out,&mut 100_000,1,None,false,Some(&metadata),Some(&mut t)).unwrap();
 let layout=accounting_layout();let (left,units)=pac_fallback_check(&m,&t,&out,layout,2_000_000).unwrap();assert_eq!(units,11);
 let used=2_000_000-left;assert_eq!(pac_fallback_check(&m,&t,&out,layout,used).unwrap(),(0,11));assert!(pac_fallback_check(&m,&t,&out,layout,used-1).is_err());
 let mut wrong=layout;wrong.handle_bytes+=1;assert!(pac_fallback_check(&m,&t,&out,wrong,2_000_000).is_err());
 let mut forged=t.clone();for (i,s) in forged.iter_mut().take(3).enumerate(){let a=&mut s.allocation_attempts[0];if i==0{a.request.payload_bytes+=1;s.resource_events[0].payload_bytes+=1;s.resource_events[0].charge+=1;}else{a.before+=1;}*a.after.as_mut().unwrap()+=1;if i>0{*a.after_collection.as_mut().unwrap()+=1;}}
 assert!(crate::resource_accounting::audit_attempts(&forged,layout,&mut 2_000_000).is_ok());
 assert!(pac_fallback_check(&m,&forged,&out,layout,2_000_000).is_err());
}

#[cfg(test)]
#[test]
fn prc_success_conservation(){
 use crate::semantic_correspondence::prc_check;
 let _guard=FrsLimits::set(1,None);
 let mut instructions=vec![Inst::Text(2,"a".into()),Inst::Text(0,"b".into())];for _ in 0..254{instructions.push(Inst::Const(1,Value::Int(0)));}instructions.push(Inst::Print(0));
 let m=Mir{slots:vec![Type::String,Type::Int,Type::String],blocks:vec![Block{instructions,term:Some(Term::Return)}]};
 let mut t=vec![];let mut out=vec![];run_exceptional_trace(&m,&mut out,&mut t).unwrap();let layout=accounting_layout();
 let r=prc_check(&m,&t,&out,layout,2_000_000).unwrap();assert_eq!((r.committed,r.live,r.reclaimed,r.rejected),(4,2,2,None));
 let used=2_000_000-r.remaining_budget;assert_eq!(prc_check(&m,&t,&out,layout,used).unwrap().remaining_budget,0);assert!(prc_check(&m,&t,&out,layout,used-1).is_err());
 let mut forged=t.clone();let e=&mut forged[255].safepoints[0];e.roots.clear();e.survivors.clear();e.graph.clear();assert!(prc_check(&m,&forged,&out,layout,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn prc_failure_causes(){
 use crate::semantic_correspondence::prc_check;
 use crate::resource_accounting::PressureCause;
 let bytes=accounting_layout().object_bytes+1;
 for (objects,limit,cause) in [(1,None,PressureCause::ObjectLimit),(10000,Some(bytes),PressureCause::ByteLimit),(1,Some(bytes),PressureCause::Both)]{
  let _guard=FrsLimits::set(objects,limit);
  let m=Mir{slots:vec![Type::String,Type::Optional(Box::new(Type::String))],blocks:vec![Block{instructions:vec![Inst::Text(0,"a".into()),Inst::Wrap(1,"Some".into(),Some(0))],term:Some(Term::Return)}]};
  let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN004");let layout=accounting_layout();
  let r=prc_check(&m,&t,&out,layout,2_000_000).unwrap();assert_eq!((r.committed,r.live,r.reclaimed,r.rejected),(2,2,0,Some(cause)));
  let mut forged=t.clone();forged.last_mut().unwrap().rollback=None;assert!(prc_check(&m,&forged,&out,layout,2_000_000).is_err());
 }
}

#[cfg(test)]
#[test]
fn tac_retained_destination_differential(){
 use crate::semantic_correspondence::{audit,tac_check};
 let m=Mir{slots:vec![Type::String,Type::String],blocks:vec![Block{instructions:vec![Inst::Text(0,"old".into()),Inst::Invoke(Some(0),1,vec![],(0,0)),Inst::Print(0)],term:Some(Term::Return)},Block{instructions:vec![Inst::Text(1,"new".into())],term:Some(Term::ReturnValue(1))}]};
 let mut t=vec![];let mut out=vec![];run_exceptional_trace(&m,&mut out,&mut t).unwrap();
 let left=tac_check(&m,&t,&out,2_000_000).unwrap();let used=2_000_000-left;
 assert_eq!(tac_check(&m,&t,&out,used).unwrap(),0);assert!(tac_check(&m,&t,&out,used-1).is_err());
 let e=t.iter_mut().find_map(|s|s.return_transfer.as_mut()).unwrap();assert!(e.3.is_some());e.3=None;
 assert!(audit(&m,&t,&out,2_000_000).is_ok());assert!(tac_check(&m,&t,&out,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn tac_interrupted_managed_return(){
 use crate::semantic_correspondence::tac_check;
 let m=lower(b"fn f()->String{defer{panic(\"x\")};return \"value\"}\nfn main(){print(f())}").unwrap();
 let mut t=vec![];let mut out=vec![];assert_eq!(run_exceptional_trace(&m,&mut out,&mut t).unwrap_err().code,"RUN006");
 tac_check(&m,&t,&out,2_000_000).unwrap();assert!(t.iter().all(|s|s.return_transfer.is_none()));
 let p=t.iter().find_map(|s|s.payload_values.first()).copied().unwrap();
 let mut forged=t.clone();let s=forged.iter_mut().find(|s|!s.payload_values.is_empty()).unwrap();s.return_transfer=Some((p.0,0,0,None,p.3));
 assert!(tac_check(&m,&forged,&out,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn tac_result_propagation_identity(){
 use crate::semantic_correspondence::tac_check;
 let m=lower(b"fn f()->Result[Int,String]{return Err(\"bad\")}\nfn g()->Result[Int,String]{defer{print(2)};let x=f()?;return Ok(x)}\nfn main(){g();print(3)}").unwrap();
 let mut t=vec![];let mut out=vec![];run_exceptional_trace(&m,&mut out,&mut t).unwrap();
 tac_check(&m,&t,&out,2_000_000).unwrap();
 let s=t.iter_mut().find(|s|s.continuations.iter().any(|(_,r)|matches!(r,CleanupReason::ResultPropagation(_)))&&!s.payload_values.is_empty()).unwrap();s.payload_values[0].1+=1;
 assert!(tac_check(&m,&t,&out,2_000_000).is_err());
}
