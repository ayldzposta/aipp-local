//! Syntax-only AST. Token spans use original UTF-8 byte offsets.
use crate::{Token, Kind, Diagnostic, lex};
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node { pub kind: &'static str, pub text: String, pub start: usize, pub end: usize, pub children: Vec<Node> }
struct Parser { ts: Vec<Token>, i: usize, depth: usize }
pub fn parse(bytes: &[u8]) -> Result<Node, Diagnostic> {
    let mut p=Parser {ts:lex(bytes)?,i:0,depth:0};
    p.node("program", |p| {let mut v=vec![]; p.seps(); while p.cur().kind!=Kind::Eof {v.push(p.decl()?);p.seps();} Ok(v)})
}
impl Parser {
 fn cur(&self)->&Token {&self.ts[self.i]}
 fn at(&self,s:&str)->bool {self.cur().text==s && self.cur().kind!=Kind::Eof}
 fn err(&self,msg:&'static str)->Diagnostic {Diagnostic{code:"PAR001",start:self.cur().start,end:self.cur().end,message:msg}}
 fn bump(&mut self)->Node {let t=self.cur().clone(); if t.kind!=Kind::Eof {self.i+=1;} Node{kind:match t.kind {Kind::Id=>"identifier",Kind::Int=>"integer",Kind::Float=>"float",Kind::Dec=>"decimal",Kind::String=>"string",_=>"token"},text:t.text,start:t.start,end:t.end,children:vec![]}}
 fn eat(&mut self,s:&str)->bool {if self.at(s){self.bump();true}else{false}}
 fn need(&mut self,s:&str)->Result<(),Diagnostic>{if self.eat(s){Ok(())}else{Err(self.err("unexpected token"))}}
 fn id(&mut self)->Result<Node,Diagnostic>{if self.cur().kind==Kind::Id{Ok(self.bump())}else{Err(self.err("expected identifier"))}}
 fn seps(&mut self){while self.cur().kind==Kind::Sep{self.bump();}}
 fn node<F>(&mut self,k:&'static str,f:F)->Result<Node,Diagnostic> where F:FnOnce(&mut Self)->Result<Vec<Node>,Diagnostic>{
 if self.depth>=128{return Err(self.err("syntax nesting limit exceeded"));} let start=self.cur().start;let i=self.i;self.depth+=1;let r=f(self);self.depth-=1;let children=r?;let end=if self.i>i{self.ts[self.i-1].end}else{start};Ok(Node{kind:k,text:String::new(),start,end,children})}
 fn list<F>(&mut self,end:&str,mut f:F)->Result<Vec<Node>,Diagnostic> where F:FnMut(&mut Self)->Result<Node,Diagnostic>{let mut v=vec![];if !self.at(end){loop{v.push(f(self)?);if !self.eat(","){break;}}}self.need(end)?;Ok(v)}
 fn generics(&mut self)->Result<Vec<Node>,Diagnostic>{if self.eat("["){if self.at("]"){return Err(self.err("expected generic parameter"));}self.list("]",|p|p.id())}else{Ok(vec![])}}
 fn ty(&mut self)->Result<Node,Diagnostic>{self.node("type",|p|{let mut v=vec![p.qualified_id()?];if p.eat("["){if p.at("]"){return Err(p.err("expected type argument"));}v.extend(p.list("]",|p|if p.cur().kind==Kind::Int{Ok(p.bump())}else{p.ty()})?);}if p.at("?"){v.push(p.bump());}Ok(v)})}
 fn decl(&mut self)->Result<Node,Diagnostic>{match self.cur().text.as_str(){
 "import"=>self.node("import",|p|{p.bump();let mut v=vec![p.id()?];while p.eat("."){v.push(p.id()?);}Ok(v)}),
 "fn"=>self.function(),"struct"=>self.aggregate(false),"enum"=>self.aggregate(true),
 "impl"=>self.node("impl",|p|{p.bump();let mut v=vec![p.id()?];p.need("{")?;p.seps();while !p.at("}"){v.push(p.function()?);p.seps();}p.need("}")?;Ok(v)}),_=>Err(self.err("expected declaration"))}}
 fn function(&mut self)->Result<Node,Diagnostic>{self.node("function",|p|{p.need("fn")?;let mut v=vec![p.id()?];v.push(p.node("generics",|p|p.generics())?);p.need("(")?;v.push(p.node("parameters",|p|p.list(")",|p|p.node("parameter",|p|{if p.at("self"){Ok(vec![p.bump()])}else{let n=p.id()?;p.need(":")?;Ok(vec![n,p.ty()?])}})))?);if p.eat("->"){v.push(p.ty()?);}v.push(p.block()?);Ok(v)})}
 fn members<F>(&mut self,mut f:F)->Result<Vec<Node>,Diagnostic> where F:FnMut(&mut Self)->Result<Node,Diagnostic>{self.seps();let mut v=vec![];while !self.at("}"){v.push(f(self)?);if self.at("}"){break;}if !self.eat(",") && self.cur().kind!=Kind::Sep{return Err(self.err("expected member separator"));}self.seps();}self.need("}")?;Ok(v)}
 fn aggregate(&mut self,en:bool)->Result<Node,Diagnostic>{self.node(if en{"enum"}else{"struct"},|p|{p.bump();let mut v=vec![p.id()?];v.push(p.node("generics",|p|p.generics())?);p.need("{")?;let members=p.members(|p|p.node(if en{"variant"}else{"field"},|p|{let mut v=vec![p.id()?];if en{if p.eat("("){if p.at(")"){return Err(p.err("expected payload type"));}v.extend(p.list(")",|p|p.ty())?);}}else{p.need(":")?;v.push(p.ty()?);}Ok(v)}))?;if en && members.is_empty(){return Err(p.err("expected enum variant"));}v.extend(members);Ok(v)})}
 fn block(&mut self)->Result<Node,Diagnostic>{self.node("block",|p|{p.need("{")?;p.seps();let mut v=vec![];while !p.at("}"){v.push(p.stmt()?);if !p.at("}") && p.cur().kind!=Kind::Sep{return Err(p.err("expected statement separator"));}p.seps();}p.need("}")?;Ok(v)})}
 fn stmt(&mut self)->Result<Node,Diagnostic>{match self.cur().text.as_str(){
 "let"|"var"=>self.node("binding",|p|{let mut v=vec![p.bump(),p.id()?];if p.eat(":"){v.push(p.ty()?);}p.need("=")?;v.push(p.expr(0,true)?);Ok(v)}),
 "return"=>self.node("return",|p|{p.bump();if p.at("}")||p.cur().kind==Kind::Sep{Ok(vec![])}else{Ok(vec![p.expr(0,true)?])}}),
 "if"=>self.node("if",|p|{p.bump();let mut v=vec![p.expr(0,false)?,p.block()?];if p.eat("else"){v.push(if p.at("if"){p.stmt()?}else{p.block()?});}Ok(v)}),
 "while"=>self.node("while",|p|{p.bump();Ok(vec![p.expr(0,false)?,p.block()?])}),
 "for"=>self.node("for",|p|{p.bump();let n=p.id()?;p.need("in")?;Ok(vec![n,p.expr(0,false)?,p.block()?])}),
 "defer"=>self.node("defer",|p|{p.bump();Ok(vec![p.block()?])}),
 _=>{if self.cur().kind==Kind::Id && self.ts.get(self.i+1).is_some_and(|t|matches!(t.text.as_str(),"="|"+="|"-=")){self.node("assignment",|p|Ok(vec![p.id()?,p.bump(),p.expr(0,true)?]))}else{self.expr(0,true)}}}}
 fn expr(&mut self,min:u8,record:bool)->Result<Node,Diagnostic>{if self.depth>=128{return Err(self.err("expression nesting limit exceeded"));}self.depth+=1;let r=self.expr_inner(min,record);self.depth-=1;r}
 fn expr_inner(&mut self,min:u8,record:bool)->Result<Node,Diagnostic>{
 let mut lhs=if self.at("!")||self.at("-"){let op=self.bump();let rhs=self.expr(9,record)?;join("unary",vec![op,rhs])}else{self.primary(record)?};
 let mut nonassoc=0;
 loop {if min<=10 {if self.eat("."){lhs=join("member",vec![lhs,self.id()?]);continue;}if self.eat("("){let mut v=vec![lhs];v.extend(self.list(")",|p|p.expr(0,true))?);lhs=join("call",v);lhs.end=self.ts[self.i-1].end;continue;}if self.eat("["){let rhs=self.expr(0,true)?;self.need("]")?;lhs=join("index",vec![lhs,rhs]);lhs.end=self.ts[self.i-1].end;continue;}if self.at("?"){lhs=join("try",vec![lhs,self.bump()]);continue;}}
 let (prec,right,non)=match self.cur().text.as_str(){"??"=>(1,true,false),"||"=>(2,false,false),"&&"=>(3,false,false),"=="|"!="=>(4,false,true),"<"|"<="|">"|">="=>(5,false,true),".."|"..="=>(6,false,true),"+"|"-"=>(7,false,false),"*"|"/"|"%"=>(8,false,false),_=>break};if prec<min{break;}if non && nonassoc==prec{return Err(self.err("chained non-associative operator"));}if non{nonassoc=prec;}let op=self.bump();let rhs=self.expr(if right{prec}else{prec+1},record)?;lhs=join("binary",vec![lhs,op,rhs]);}
 Ok(lhs)}
 fn qualified_id(&mut self)->Result<Node,Diagnostic>{let mut n=self.id()?;while self.eat("."){let part=self.id()?;n.text.push('.');n.text.push_str(&part.text);n.end=part.end;}Ok(n)}
 fn record_ahead(&self)->bool{let mut i=self.i+1;while self.ts.get(i).is_some_and(|t|t.text==".")&&self.ts.get(i+1).is_some_and(|t|t.kind==Kind::Id){i+=2;}self.ts.get(i).is_some_and(|t|t.text=="{")}
 fn primary(&mut self,record:bool)->Result<Node,Diagnostic>{if self.at("("){return self.node("group",|p|{p.bump();let e=p.expr(0,true)?;p.need(")")?;Ok(vec![e])});}if self.at("["){return self.node("list",|p|{p.bump();p.list("]",|p|p.expr(0,true))});}
 if self.cur().kind==Kind::Id && record && self.record_ahead(){return self.node("record",|p|{let mut v=vec![p.qualified_id()?];p.need("{")?;let m=p.members(|p|p.node("record_field",|p|{let n=p.id()?;p.need(":")?;Ok(vec![n,p.expr(0,true)?])}))?;if m.is_empty(){return Err(p.err("expected record field"));}v.extend(m);Ok(v)});}
 if matches!(self.cur().kind,Kind::Id|Kind::Int|Kind::Float|Kind::Dec|Kind::String)||matches!(self.cur().text.as_str(),"true"|"false"|"none"|"self"){Ok(self.bump())}else{Err(self.err("expected expression"))}}
}
fn join(kind:&'static str,children:Vec<Node>)->Node{Node{kind,text:String::new(),start:children.first().unwrap().start,end:children.last().unwrap().end,children}}
