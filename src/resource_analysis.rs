//! Diagnostic-only, context/field/flow-insensitive allocation-site may-alias analysis.
//! A site denotes any number of dynamic instances, never a unique live handle.
use crate::{Diagnostic,mir::{self,Mir,Inst,Term},semantic::Type};
use std::collections::{BTreeSet,VecDeque};
#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
pub struct Site {pub block:usize,pub instruction:usize}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct Access {pub at:Site,pub slot:usize,pub possible_sites:BTreeSet<Site>}
#[derive(Debug,Clone)]
pub struct Report {pub aliases:Vec<BTreeSet<Site>>,pub closes:Vec<Access>,pub reads:Vec<Access>,pub returned_sites:BTreeSet<Site>,pub complete:bool,pub work:usize}
fn resource(t:&Type)->bool{match t{Type::File|Type::Named(_)|Type::Aggregate(..)=>true,Type::List(t)|Type::Optional(t)=>resource(t),Type::Result(a,b)=>resource(a)||resource(b),_=>false}}
fn budget()->Diagnostic{Diagnostic{code:"SRA001",start:0,end:0,message:"resource analysis budget exceeded"}}
const LIMIT:usize=2_000_000;
fn tick(work:&mut usize,n:usize,cap:usize)->Result<(),Diagnostic>{*work=work.checked_add(n).ok_or_else(budget)?;if *work>cap{Err(budget())}else{Ok(())}}
/// Analyze verified MIR; no language rejection or runtime safety certification.
pub fn analyze(m:&Mir)->Result<Report,Diagnostic>{
 let mut remaining=20_000_000;mir::verify_with_budget(m,&mut remaining)?;
 analyze_verified(m, &mut remaining)
}
pub(crate) fn analyze_verified(m:&Mir,remaining:&mut usize)->Result<Report,Diagnostic>{
 let cap=LIMIT.min(*remaining);let mut work=0;let mut edges=vec![BTreeSet::new();m.slots.len()];let mut aliases=vec![BTreeSet::new();m.slots.len()];
 let mut calls=vec![];let mut reads=vec![];let mut closes=vec![];let mut returns=BTreeSet::new();
 let mut reachable=BTreeSet::new();let mut todo=vec![0];
 while let Some(b)=todo.pop(){tick(&mut work,1,cap)?;if !reachable.insert(b){continue}let block=&m.blocks[b];for i in &block.instructions{match i{Inst::Invoke(_,e,_,_)|Inst::PushCleanup(e)=>todo.push(*e),_=>{}}}match block.term.as_ref().unwrap(){Term::Jump(t)=>todo.push(*t),Term::Branch(_,a,b)=>{todo.push(*a);todo.push(*b)},_=>{}}}
 let mut link=|a:usize,d:usize|->Result<(),Diagnostic>{tick(&mut work,1,cap)?;if resource(&m.slots[a])&&resource(&m.slots[d]){edges[a].insert(d);}Ok(())};
 for &b in &reachable{for (j,i) in m.blocks[b].instructions.iter().enumerate(){let at=Site{block:b,instruction:j};match i{
 Inst::FileOpen(d,_)=>{aliases[*d].insert(at);},
 Inst::Copy(d,a)|Inst::Index(d,a,_,_)|Inst::Unwrap(d,a)|Inst::ResultValue(d,a,_)|Inst::Field(d,a,_)=>link(*a,*d)?,
 Inst::Wrap(d,_,Some(a))=>link(*a,*d)?,
 Inst::List(d,x)|Inst::Enum(d,_,x)|Inst::Builtin(d,_,x,_)=>for a in x{link(*a,*d)?},
 Inst::Record(d,x)=>for (_,a) in x{link(*a,*d)?},
 Inst::Invoke(d,e,args,_)=>{for (param,arg) in args{link(*arg,*param)?}calls.push((*d,*e));},
 Inst::FileClose(a)=>closes.push((at,*a)),Inst::FileRead(_,a)=>reads.push((at,*a)),_=>{}
 }}if let Some(Term::ReturnValue(a))=&m.blocks[b].term{returns.insert(*a);}}
 // Context-insensitive return summaries, with recursive calls solved by the same fixed point.
 let mut traversal=0;for (d,e) in calls{if let Some(d)=d{let mut seen=BTreeSet::new();let mut q=vec![e];while let Some(b)=q.pop(){tick(&mut traversal,1,cap)?;if !seen.insert(b){continue} // only normal callable CFG, not nested calls
 match m.blocks[b].term.as_ref().unwrap(){Term::ReturnValue(a)=>link(*a,d)?,Term::Jump(t)=>q.push(*t),Term::Branch(_,a,b)=>{q.push(*a);q.push(*b)},_=>{}}
 }}}
 drop(link);tick(&mut work,traversal,cap)?;
 let mut queue:VecDeque<usize>=aliases.iter().enumerate().filter(|(_,s)|!s.is_empty()).map(|(i,_)|i).collect();let mut queued=vec![false;m.slots.len()];for &i in &queue{queued[i]=true;}
 while let Some(a)=queue.pop_front(){queued[a]=false;let sites=aliases[a].clone();tick(&mut work,sites.len()+1,cap)?;for &d in &edges[a]{tick(&mut work,sites.len()+1,cap)?;let old=aliases[d].len();aliases[d].extend(sites.iter().copied());if aliases[d].len()!=old&&!queued[d]{queued[d]=true;queue.push_back(d);}}}
 let mut returned_sites=BTreeSet::new();for a in returns{tick(&mut work,aliases[a].len()+1,cap)?;returned_sites.extend(aliases[a].iter().copied());}
 let mut access=|xs:Vec<(Site,usize)>|->Result<Vec<Access>,Diagnostic>{xs.into_iter().map(|(at,slot)|{tick(&mut work,aliases[slot].len()+1,cap)?;Ok(Access{at,slot,possible_sites:aliases[slot].clone()})}).collect()};
 let closes=access(closes)?;let reads=access(reads)?;drop(access);
 *remaining=remaining.checked_sub(work).ok_or_else(budget)?;
 Ok(Report{aliases,closes,reads,returned_sites,complete:false,work})
}
