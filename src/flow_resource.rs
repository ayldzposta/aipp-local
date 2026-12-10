//! Diagnostic-only normal-CFG analysis. Allocation sites are not unique objects.
use crate::{Diagnostic,mir::{Mir,Inst,Term},resource_analysis::{self,Site}};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum State { Open, Closed, Unknown }
#[derive(Clone,Debug,Default,PartialEq,Eq)] struct Env { slots:BTreeMap<usize,BTreeSet<Site>>, states:BTreeMap<Site,State> }
#[derive(Clone,Debug)] pub struct Access {pub at:Site,pub sites:BTreeSet<Site>,pub state:State}
#[derive(Clone,Debug)] pub struct Report {pub reads:Vec<Access>,pub closes:Vec<Access>,pub work:usize,pub complete:bool}
fn limit()->Diagnostic{Diagnostic{code:"SRA001",start:0,end:0,message:"flow analysis budget exceeded"}}
fn charge(w:&mut usize,n:usize,cap:usize)->Result<(),Diagnostic>{*w=w.checked_add(n).ok_or_else(limit)?;if *w>cap{Err(limit())}else{Ok(())}}
fn size(e:&Env)->usize{e.slots.values().map(|s|s.len()+1).sum::<usize>()+e.states.len()+1}
fn get(e:&Env,a:usize)->BTreeSet<Site>{e.slots.get(&a).cloned().unwrap_or_default()}
fn put(e:&mut Env,d:usize,s:BTreeSet<Site>){if s.is_empty(){e.slots.remove(&d);}else{e.slots.insert(d,s);}}
fn join(a:&mut Env,b:&Env){for (k,v) in &b.slots{a.slots.entry(*k).or_default().extend(v.iter().copied());}let keys:BTreeSet<_>=a.states.keys().chain(b.states.keys()).copied().collect();for k in keys{let x=a.states.get(&k);let y=b.states.get(&k);let s=if x==y{x.copied().unwrap_or(State::Unknown)}else{State::Unknown};a.states.insert(k,s);}}
fn access(e:&Env,at:Site,a:usize)->Access{let sites=get(e,a);let state=if !sites.is_empty()&&sites.iter().all(|s|e.states.get(s)==Some(&State::Open)){State::Open}else if !sites.is_empty()&&sites.iter().all(|s|e.states.get(s)==Some(&State::Closed)){State::Closed}else{State::Unknown};Access{at,sites,state}}
/// Calls use conservative global summaries; cleanup and exceptional edges are not certified.
pub fn analyze(m:&Mir)->Result<Report,Diagnostic>{
 let mut remaining=20_000_000;crate::mir::verify_with_budget(m,&mut remaining)?;
 let global=resource_analysis::analyze_verified(m,&mut remaining)?;let mut work=global.work;let cap=2_000_000.min(remaining.saturating_add(work));
 let mut incoming:Vec<Option<Env>>=vec![None;m.blocks.len()];let mut queue=VecDeque::new();incoming[0]=Some(Env::default());queue.push_back(0);
 // Seed callable parameters conservatively, independent of caller context.
 for b in &m.blocks{for i in &b.instructions{if let Inst::Invoke(_,entry,args,_)=i{let mut e=Env::default();for (p,_) in args{charge(&mut work,global.aliases[*p].len()+1,cap)?;put(&mut e,*p,global.aliases[*p].clone());}if let Some(old)=&mut incoming[*entry]{join(old,&e);}else{incoming[*entry]=Some(e);queue.push_back(*entry);}}}}
 let mut reads=BTreeMap::new();let mut closes=BTreeMap::new();
 while let Some(b)=queue.pop_front(){charge(&mut work,size(incoming[b].as_ref().unwrap()),cap)?;let mut e=incoming[b].as_ref().unwrap().clone();
 for (j,i) in m.blocks[b].instructions.iter().enumerate(){charge(&mut work,size(&e),cap)?;let at=Site{block:b,instruction:j};match i{
 Inst::FileOpen(d,_)=>{put(&mut e,*d,BTreeSet::from([at]));let state=if e.states.contains_key(&at){State::Unknown}else{State::Open};e.states.insert(at,state);}, // Conditional on a resource existing; repeated sites widen.
 Inst::Copy(d,a)|Inst::Index(d,a,_,_)|Inst::Unwrap(d,a)|Inst::ResultValue(d,a,true)|Inst::Field(d,a,_)=>{let s=get(&e,*a);put(&mut e,*d,s);},
 Inst::ResultValue(d,_,false)=>{put(&mut e,*d,global.aliases[*d].clone());},
 Inst::Wrap(d,_,a)=>{let s=a.map(|a|get(&e,a)).unwrap_or_default();put(&mut e,*d,s);},
 Inst::List(d,x)|Inst::Enum(d,_,x)|Inst::Builtin(d,_,x,_)=>{let s=x.iter().flat_map(|a|get(&e,*a)).collect();put(&mut e,*d,s);},
 Inst::Record(d,x)=>{let s=x.iter().flat_map(|(_,a)|get(&e,*a)).collect();put(&mut e,*d,s);},
 Inst::RunCleanup(_)|Inst::RunCleanupExit(..)=>{for s in e.states.values_mut(){*s=State::Unknown;}for (i,a) in global.aliases.iter().enumerate(){charge(&mut work,a.len()+1,cap)?;put(&mut e,i,a.clone());}},
 Inst::Invoke(d,_,_,_)=>{for s in e.states.values_mut(){*s=State::Unknown;}if let Some(d)=d{put(&mut e,*d,global.aliases[*d].clone());}},
 Inst::FileClose(a)=>{let x=access(&e,at,*a);for s in &x.sites{let next=if e.states.get(s)==Some(&State::Closed){State::Closed}else{State::Unknown};e.states.insert(*s,next);}closes.insert(at,x);},
 Inst::FileRead(d,a)=>{reads.insert(at,access(&e,at,*a));put(&mut e,*d,BTreeSet::new());},
 Inst::Const(d,_)|Inst::Text(d,_)|Inst::Binary(d,_,_,_)|Inst::BinaryAt(d,_,_,_,_)|Inst::StringOp(d,_,_)|Inst::FileClosed(d,_)|Inst::IsSome(d,_)|Inst::IsOk(d,_)=>put(&mut e,*d,BTreeSet::new()),_=>{}
 }}
 let targets=match m.blocks[b].term.as_ref().unwrap(){Term::Jump(t)=>vec![*t],Term::Branch(_,a,b)=>vec![*a,*b],_=>vec![]};
 for t in targets{charge(&mut work,size(&e)+incoming[t].as_ref().map(size).unwrap_or(0),cap)?;let changed=if let Some(old)=&mut incoming[t]{let before=old.clone();join(old,&e);*old!=before}else{incoming[t]=Some(e.clone());true};if changed&&!queue.contains(&t){queue.push_back(t);}}
 }
 if work.saturating_sub(global.work)>remaining{return Err(limit())}
 Ok(Report{reads:reads.into_values().collect(),closes:closes.into_values().collect(),work,complete:false})
}
