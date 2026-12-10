//! Bounded static specialization planning; not native code emission.
use crate::{Diagnostic,parser::Node,semantic::{Type,subst}};
use std::collections::{HashMap,VecDeque};
#[derive(Clone,Debug)] pub(crate) struct Call {pub span:(usize,usize),pub caller:String,pub callee:String,pub args:Vec<Type>}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct Instance {pub function:String,pub args:Vec<Type>}
fn limit()->Diagnostic{Diagnostic{code:"GEN001",start:0,end:0,message:"specialization budget exceeded"}}
pub(crate) fn depth(t:&Type)->usize{match t{Type::List(x)|Type::Optional(x)=>1+depth(x),Type::Result(x,y)=>1+depth(x).max(depth(y)),Type::Aggregate(_,a)=>1+a.iter().map(depth).max().unwrap_or(0),_=>1}}
// Count expanded nodes without constructing the substituted tree.
pub(crate) fn cost(t:&Type,m:&HashMap<String,Type>,budget:&mut usize)->Result<(),Diagnostic>{
 *budget=budget.checked_sub(1).ok_or_else(limit)?;
 match t{Type::Named(n)=>{if let Some(v)=m.get(n){cost(v,&HashMap::new(),budget)?;}},Type::List(x)|Type::Optional(x)=>cost(x,m,budget)?,Type::Result(x,y)=>{cost(x,m,budget)?;cost(y,m,budget)?;},Type::Aggregate(_,a)=>{for x in a{cost(x,m,budget)?;}},_=>{}}Ok(())
}
pub(crate) fn plan(ast:&Node,calls:&[Call])->Result<Vec<Instance>,Diagnostic>{
 let params:HashMap<String,Vec<String>>=ast.children.iter().filter(|d|d.kind=="function").map(|d|(d.children[0].text.clone(),d.children[1].children.iter().map(|x|x.text.clone()).collect())).collect();
 let mut queue=VecDeque::new();let mut out=Vec::new();
 for c in calls {if params.get(&c.caller).is_some_and(|p|p.is_empty()){let mut budget=4096;for t in &c.args{cost(t,&HashMap::new(),&mut budget)?;}queue.push_back(Instance{function:c.callee.clone(),args:c.args.clone()});if queue.len()>4096{return Err(limit());}}}
 while let Some(i)=queue.pop_front(){if out.contains(&i){continue;}if out.len()>=256||i.args.iter().any(|t|depth(t)>32){return Err(limit());}let map:HashMap<_,_>=params[&i.function].iter().cloned().zip(i.args.iter().cloned()).collect();for c in calls.iter().filter(|c|c.caller==i.function){let mut budget=4096;for t in &c.args{cost(t,&map,&mut budget)?;}queue.push_back(Instance{function:c.callee.clone(),args:c.args.iter().map(|t|subst(t,&map)).collect()});if queue.len()>4096{return Err(limit());}}out.push(i);}
 Ok(out)
}
