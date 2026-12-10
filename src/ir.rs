//! Typed HIR with explicit concrete generic call targets.
use crate::{Diagnostic,parser::Node,semantic::{Type,subst,Sig},specialize::{Instance,Call}};
use std::collections::{BTreeMap,HashMap};
#[derive(Debug,Clone)] pub struct Hir {pub kind:&'static str,pub text:String,pub span:(usize,usize),pub ty:Option<Type>,pub children:Vec<Hir>,pub instance:Option<Instance>}
#[derive(Debug)] pub struct SpecializedBody {pub instance:Instance,pub body:Hir}
#[derive(Debug)] pub struct TypedProgram {pub root:Hir,pub specializations:Vec<SpecializedBody>,pub signatures:Vec<ConcreteSignature>,nominals:HashMap<String,usize>}
#[derive(Debug,Clone)] pub struct ConcreteSignature {pub instance:Instance,pub args:Vec<Type>,pub ret:Type}
type Types=BTreeMap<(usize,usize,&'static str),Type>;
fn tree(n:&Node,types:&Types,map:&HashMap<String,Type>,calls:&[Call])->Hir{Hir{kind:n.kind,text:n.text.clone(),span:(n.start,n.end),ty:types.get(&(n.start,n.end,n.kind)).map(|t|subst(t,map)),children:n.children.iter().map(|x|tree(x,types,map,calls)).collect(),instance:if n.kind=="call"{calls.iter().find(|c|c.span==(n.start,n.end)).map(|c|Instance{function:c.callee.clone(),args:c.args.iter().map(|t|subst(t,map)).collect()})}else{None}}}
fn invalid()->Diagnostic{Diagnostic{code:"GEN001",start:0,end:0,message:"invalid specialization target"}}
fn concrete(t:&Type,nominals:&HashMap<String,usize>)->bool{match t{Type::Named(n)=>nominals.get(n)==Some(&0),Type::Aggregate(n,a)=>nominals.get(n)==Some(&a.len())&&a.iter().all(|t|concrete(t,nominals)),Type::List(t)|Type::Optional(t)=>concrete(t,nominals),Type::Result(a,b)=>concrete(a,nominals)&&concrete(b,nominals),_=>true}}
fn verify_tree(n:&Hir,p:&TypedProgram)->Result<(),Diagnostic>{
 if n.ty.as_ref().is_some_and(|t|!concrete(t,&p.nominals)){return Err(invalid())}
 if n.instance.is_some()&&n.kind!="call"{return Err(invalid())}
 if n.kind=="call"{if let Some(c)=n.children.first(){if c.kind=="identifier"{
 let generic=p.root.children.iter().any(|f|f.kind=="function"&&f.children[0].text==c.text&&!f.children[1].children.is_empty());
 if generic!=n.instance.is_some(){return Err(invalid())}
 let key=n.instance.clone().unwrap_or_else(||Instance{function:c.text.clone(),args:vec![]});
 if key.function!=c.text{return Err(invalid())}
 if let Some(sig)=p.signatures.iter().find(|s|s.instance==key){if sig.args.len()+1!=n.children.len()||n.ty.as_ref()!=Some(&sig.ret)||!n.children[1..].iter().zip(&sig.args).all(|(a,t)|a.ty.as_ref()==Some(t)){return Err(invalid())}}
 else if generic||p.root.children.iter().any(|f|f.kind=="function"&&f.children[0].text==c.text){return Err(invalid())}
 }else if n.instance.is_some(){return Err(invalid())}}else{return Err(invalid())}}
 for c in &n.children{verify_tree(c,p)?;}Ok(())
}
pub fn verify(p:&TypedProgram)->Result<(),Diagnostic>{
 for (i,s) in p.signatures.iter().enumerate(){if p.signatures[..i].iter().any(|a|a.instance==s.instance)||!s.instance.args.iter().chain(&s.args).chain(std::iter::once(&s.ret)).all(|t|concrete(t,&p.nominals)){return Err(invalid())}if !s.instance.args.is_empty()&&!p.specializations.iter().any(|b|b.instance==s.instance){return Err(invalid())}}
 for (i,b) in p.specializations.iter().enumerate(){if p.specializations[..i].iter().any(|a|a.instance==b.instance)||!p.signatures.iter().any(|s|s.instance==b.instance){return Err(invalid())}verify_tree(&b.body,p)?;}
 for f in &p.root.children{if f.kind=="function"&&f.children[1].children.is_empty(){verify_tree(f,p)?;}}Ok(())
}
pub(crate) fn lower(ast:Node,types:Types,instances:Vec<Instance>,calls:&[Call],funcs:&HashMap<String,Sig>,nominals:&HashMap<String,Vec<String>>)->Result<TypedProgram,Diagnostic>{
 let mut signatures=vec![];
 let mut keys:Vec<_>=funcs.iter().filter(|(_,s)|s.params.is_empty()).map(|(n,_)|Instance{function:n.clone(),args:vec![]}).collect();keys.sort_by(|a,b|a.function.cmp(&b.function));keys.extend(instances.iter().cloned());
 for instance in keys{let sig=funcs.get(&instance.function).ok_or_else(invalid)?;if sig.params.len()!=instance.args.len(){return Err(invalid())}let map:HashMap<_,_>=sig.params.iter().cloned().zip(instance.args.iter().cloned()).collect();let mut budget=4096;for t in sig.args.iter().chain(std::iter::once(&sig.ret)){crate::specialize::cost(t,&map,&mut budget)?;}signatures.push(ConcreteSignature{instance,args:sig.args.iter().map(|t|subst(t,&map)).collect(),ret:subst(&sig.ret,&map)});}
 let specializations=instances.into_iter().map(|instance|{let f=ast.children.iter().find(|d|d.kind=="function"&&d.children[0].text==instance.function).expect("planner invariant");let map=f.children[1].children.iter().map(|p|p.text.clone()).zip(instance.args.iter().cloned()).collect();let body=tree(f.children.last().unwrap(),&types,&map,calls);SpecializedBody{instance,body}}).collect();
 let p=TypedProgram{root:tree(&ast,&types,&HashMap::new(),calls),specializations,signatures,nominals:nominals.iter().map(|(n,p)|(n.clone(),p.len())).collect()};verify(&p)?;Ok(p)
}
