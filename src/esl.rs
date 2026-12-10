//! Finite context-sensitive slot/control summaries. Diagnostic, not a certificate.
use crate::{Diagnostic,mir::{self,Mir,Inst,Term,CleanupReason,InstructionSite}};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
const U:u8=1; const S:u8=2; const H:u8=4;
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct Key{entry:usize,pending:bool,slots:Vec<u8>}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
enum Reason{Normal,Return(Option<usize>),ResultPropagation(usize),Unwind}
impl Reason{fn from(r:CleanupReason)->Self{match r{CleanupReason::Normal=>Self::Normal,CleanupReason::Return(v)=>Self::Return(v),CleanupReason::ResultPropagation(v)=>Self::ResultPropagation(v),CleanupReason::Unwind=>Self::Unwind}}fn raw(self)->CleanupReason{match self{Self::Normal=>CleanupReason::Normal,Self::Return(v)=>CleanupReason::Return(v),Self::ResultPropagation(v)=>CleanupReason::ResultPropagation(v),Self::Unwind=>CleanupReason::Unwind}}}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct Projection{pc:usize,ip:usize,pending:bool,active:Vec<usize>,running:Vec<(usize,Reason)>}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct Local{pc:usize,ip:usize,pending:bool,slots:Vec<u8>,active:Vec<usize>,running:Vec<(usize,Option<(usize,usize)>,usize,Reason)>}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Summary{pub returned:bool,pub return_mask:u8,pub unhandled:bool,pub aborted:bool,pub resource_failure:bool}
impl Summary{fn merge(&mut self,b:Self)->bool{let old=*self;self.returned|=b.returned;self.return_mask|=b.return_mask;self.unhandled|=b.unhandled;self.aborted|=b.aborted;self.resource_failure|=b.resource_failure;old!=*self}}
#[derive(Debug)]
pub struct Report{pub main:Summary,pub contexts:usize,pub rounds:usize,pub states:usize,pub root_obligations:BTreeMap<(usize,usize),BTreeSet<usize>>,pub registrations:usize,pub dispatches:usize,pub completions:usize,pub interruptions:usize,pub complete:bool, projections:BTreeSet<Projection>,pub dependency_edges:usize, edges:BTreeMap<(Key,Local),BTreeSet<Local>>, calls:BTreeMap<(Key,Local),BTreeSet<Key>>, pub transition_count:usize, summaries:BTreeMap<Key,Summary>, terminals:BTreeMap<(Key,Local),Summary>, exceptional_edges:BTreeMap<(Key,Local),BTreeSet<Local>>}
fn bad()->Diagnostic{Diagnostic{code:"MIR002",start:0,end:0,message:"ESL invalid cleanup transition"}}
fn charge(b:&mut usize,n:usize)->Result<(),Diagnostic>{*b=b.checked_sub(n).ok_or(Diagnostic{code:"SRA001",start:0,end:0,message:"ESL saturation budget exceeded"})?;Ok(())}
fn typed(m:&Mir,d:usize)->u8{if crate::independent_liveness::typed_state(&m.slots[d]).may_managed(){H}else{S}}
fn unwind(k:&Key,mut s:Local,origin:&Local,q:&mut VecDeque<(Option<Local>,Local)>,o:&mut Summary,r:&mut Report){r.interruptions+=s.running.len();s.running.clear();s.pending=true;if let Some(c)=s.active.pop(){r.dispatches+=1;s.running.push((c,None,s.active.len(),Reason::Unwind));s.pc=c;s.ip=0;r.exceptional_edges.entry((k.clone(),origin.clone())).or_default().insert(s.clone());q.push_back((Some(origin.clone()),s))}else{o.unhandled=true;r.terminals.entry((k.clone(),origin.clone())).or_default().unhandled=true;}}
fn panic(k:&Key,s:Local,origin:&Local,q:&mut VecDeque<(Option<Local>,Local)>,o:&mut Summary,r:&mut Report){if s.pending{o.aborted=true;r.terminals.entry((k.clone(),origin.clone())).or_default().aborted=true;}else{unwind(k,s,origin,q,o,r)}}
fn local(m:&Mir,k:&Key,table:&mut BTreeMap<Key,Summary>,b:&mut usize,r:&mut Report,deps:&mut BTreeMap<Key,BTreeSet<Key>>,work:&mut BTreeSet<Key>)->Result<Summary,Diagnostic>{
 let mut o=Summary::default();let mut seen=BTreeSet::new();let mut q=VecDeque::from([(None::<Local>,Local{pc:k.entry,ip:0,pending:k.pending,slots:k.slots.clone(),active:vec![],running:vec![]})]);
 while let Some((previous,mut s))=q.pop_front(){if let Some(prev)=previous{charge(b,1+prev.slots.len()+s.slots.len())?;r.edges.entry((k.clone(),prev)).or_default().insert(s.clone());}let origin=s.clone();charge(b,1+s.slots.len()+s.active.len()+s.running.len())?;if !seen.insert(s.clone()){continue}r.states+=1;
 charge(b,1+s.active.len()+s.running.len())?;r.projections.insert(Projection{pc:s.pc,ip:s.ip,pending:s.pending,active:s.active.clone(),running:s.running.iter().map(|x|(x.0,x.3)).collect()});
 // Conservative context-specific roots: all possibly managed initialized slots.
 let roots=r.root_obligations.entry((s.pc,s.ip)).or_default();for (v,x) in s.slots.iter().enumerate(){if x&H!=0{roots.insert(v);}}
 let block=&m.blocks[s.pc];if let Some(i)=block.instructions.get(s.ip){
 use crate::exceptional_machine::{panic_effect,PanicEffect};
 match panic_effect(i){PanicEffect::Always=>{panic(k,s,&origin,&mut q,&mut o,r);continue},PanicEffect::May=>panic(k,s.clone(),&origin,&mut q,&mut o,r),_=>{}}
 if matches!(i,Inst::Text(..)|Inst::List(..)|Inst::Wrap(..)|Inst::Record(..)|Inst::Enum(..)|Inst::Builtin(..)|Inst::StringOp(..)|Inst::FileOpen(..)|Inst::FileRead(..)){o.resource_failure=true;}
 s.ip+=1;match i{
 Inst::PushCleanup(c)=>{if s.active.contains(c){return Err(bad())}s.active.push(*c);r.registrations+=1;},
 Inst::RunCleanup(c)|Inst::RunCleanupExit(c,_)=>{if s.active.pop()!=Some(*c){return Err(bad())}r.dispatches+=1;let reason=match i{Inst::RunCleanupExit(_,r)=>Reason::from(*r),_=>Reason::Normal};s.running.push((*c,Some((s.pc,s.ip)),s.active.len(),reason));s.pc=*c;s.ip=0;},
 Inst::PopCleanup=>return Err(bad()),
 Inst::Invoke(d,t,args,_)=>{charge(b,m.slots.len()+args.len()+1)?;let mut slots=vec![U;m.slots.len()];for(p,a)in args{slots[*p]=s.slots[*a];}let key=Key{entry:*t,pending:s.pending,slots};charge(b,1+key.slots.len()+k.slots.len())?;if !table.contains_key(&key){work.insert(key.clone());}deps.entry(key.clone()).or_default().insert(k.clone());r.calls.entry((k.clone(),origin.clone())).or_default().insert(key.clone());let result=*table.entry(key).or_default();o.aborted|=result.aborted;if result.aborted{r.terminals.entry((k.clone(),origin.clone())).or_default().aborted=true;}o.resource_failure|=result.resource_failure;if result.unhandled{unwind(k,s.clone(),&origin,&mut q,&mut o,r)}if !result.returned{continue}if let Some(d)=d{s.slots[*d]=result.return_mask;}},
 _=>{if let Some(d)=mir::operands(i).1{s.slots[d]=match i{Inst::Copy(_,a)=>s.slots[*a],Inst::Const(..)|Inst::IsSome(..)|Inst::IsOk(..)|Inst::FileClosed(..)=>S,Inst::Text(..)|Inst::List(..)|Inst::Wrap(..)|Inst::Record(..)|Inst::Enum(..)=>H,_=>typed(m,d)};}}
 }
 }else{match block.term.as_ref().ok_or_else(bad)?{
 Term::Jump(t)=>{s.pc=*t;s.ip=0;},Term::Branch(_,a,c)=>{let mut other=s.clone();other.pc=*c;other.ip=0;q.push_back((Some(origin.clone()),other));s.pc=*a;s.ip=0;},
 Term::CleanupEnd=>{let (cleanup,resume,base,reason)=s.running.pop().ok_or_else(bad)?;if s.active.len()!=base{return Err(bad())}r.completions+=1;if let Some((pc,ip))=resume{if reason==Reason::Unwind||!crate::exceptional_machine::matches_resume(m,cleanup,InstructionSite{block:pc,instruction:ip},reason.raw()){return Err(bad())}s.pc=pc;s.ip=ip;}else{if reason!=Reason::Unwind||!s.pending{return Err(bad())}unwind(k,s,&origin,&mut q,&mut o,r);continue}},
 Term::Return|Term::ReturnValue(_)=>{if !s.active.is_empty()||!s.running.is_empty(){return Err(bad())}o.returned=true;let mask=match block.term.as_ref().unwrap(){Term::ReturnValue(v)=>s.slots[*v],_=>S};o.return_mask|=mask;let end=r.terminals.entry((k.clone(),origin.clone())).or_default();end.returned=true;end.return_mask|=mask;continue}
 }}q.push_back((Some(origin),s));
 }Ok(o)
}
/// Monotone fixed point over entry, incoming panic and abstract argument slots.
/// Counts are abstract transition visits, not dynamic instance counts.
pub fn saturate(m:&Mir,limit:usize)->Result<Report,Diagnostic>{saturate_budget(m,&mut limit.min(20_000_000))}
pub(crate) fn saturate_budget(m:&Mir,b:&mut usize)->Result<Report,Diagnostic>{mir::verify_with_budget(m,b)?;let main=Key{entry:0,pending:false,slots:vec![U;m.slots.len()]};let mut table=BTreeMap::from([(main.clone(),Summary::default())]);let mut work=BTreeSet::from([main.clone()]);let mut deps=BTreeMap::<Key,BTreeSet<Key>>::new();let mut r=Report{main:Summary::default(),contexts:0,rounds:0,states:0,root_obligations:BTreeMap::new(),registrations:0,dispatches:0,completions:0,interruptions:0,complete:false,projections:BTreeSet::new(),dependency_edges:0,edges:BTreeMap::new(),calls:BTreeMap::new(),transition_count:0,summaries:BTreeMap::new(),terminals:BTreeMap::new(),exceptional_edges:BTreeMap::new()};while let Some(k)=work.iter().next().cloned(){work.remove(&k);charge(b,1+k.slots.len())?;r.rounds+=1;let o=local(m,&k,&mut table,b,&mut r,&mut deps,&mut work)?;if table.get_mut(&k).ok_or_else(bad)?.merge(o){if let Some(callers)=deps.get(&k){for caller in callers{charge(b,1+caller.slots.len())?;work.insert(caller.clone());}}}}canonical(m,&main,&mut table,b,&mut r)?;r.main=table[&main];r.contexts=table.len();r.dependency_edges=r.calls.iter().flat_map(|((k,_),targets)|targets.iter().map(move |t|(k,t))).collect::<BTreeSet<_>>().len();r.transition_count=r.edges.values().map(|x|x.len()).sum();r.summaries=table;Ok(r)}
pub fn saturate_reference(m:&Mir,limit:usize)->Result<Report,Diagnostic>{let b=&mut limit.min(20_000_000);mir::verify_with_budget(m,b)?;let main=Key{entry:0,pending:false,slots:vec![U;m.slots.len()]};let mut table=BTreeMap::from([(main.clone(),Summary::default())]);let mut work=BTreeSet::from([main.clone()]);let mut deps=BTreeMap::<Key,BTreeSet<Key>>::new();let mut r=Report{main:Summary::default(),contexts:0,rounds:0,states:0,root_obligations:BTreeMap::new(),registrations:0,dispatches:0,completions:0,interruptions:0,complete:false,projections:BTreeSet::new(),dependency_edges:0,edges:BTreeMap::new(),calls:BTreeMap::new(),transition_count:0,summaries:BTreeMap::new(),terminals:BTreeMap::new(),exceptional_edges:BTreeMap::new()};loop{let keys:Vec<_>=table.keys().cloned().collect();let before=table.clone();for k in keys{charge(b,1+k.slots.len())?;r.rounds+=1;let o=local(m,&k,&mut table,b,&mut r,&mut deps,&mut work)?;table.get_mut(&k).ok_or_else(bad)?.merge(o);}if before==table{break}}canonical(m,&main,&mut table,b,&mut r)?;r.main=table[&main];r.contexts=table.len();r.dependency_edges=r.calls.iter().flat_map(|((k,_),targets)|targets.iter().map(move |t|(k,t))).collect::<BTreeSet<_>>().len();r.transition_count=r.edges.values().map(|x|x.len()).sum();r.summaries=table;Ok(r)}

// Rebuild reachable graph from stable summaries, discarding intermediate edges.
fn canonical(m:&Mir,main:&Key,table:&mut BTreeMap<Key,Summary>,b:&mut usize,r:&mut Report)->Result<(),Diagnostic>{
 r.edges.clear();r.calls.clear();r.terminals.clear();r.exceptional_edges.clear();r.root_obligations.clear();r.projections.clear();
 r.states=0;r.registrations=0;r.dispatches=0;r.completions=0;r.interruptions=0;
 let mut seen=BTreeSet::new();let mut work=BTreeSet::from([main.clone()]);let mut deps=BTreeMap::new();
 while let Some(k)=work.iter().next().cloned(){work.remove(&k);if !seen.insert(k.clone()){continue}charge(b,1+k.slots.len())?;
 let expected=*table.get(&k).ok_or_else(bad)?;let count=table.len();let actual=local(m,&k,table,b,r,&mut deps,&mut work)?;if table.len()!=count||actual!=expected{return Err(bad())}
 for ((caller,_),targets) in &r.calls{charge(b,1+targets.len())?;if caller==&k{for target in targets{if !seen.contains(target){work.insert(target.clone());}}}}
 }
 table.retain(|k,_|seen.contains(k));Ok(())
}
pub fn same_graph(a:&Report,b:&Report)->bool{same_summaries(a,b)&&a.edges==b.edges&&a.calls==b.calls&&a.terminals==b.terminals&&a.exceptional_edges==b.exceptional_edges&&a.root_obligations==b.root_obligations&&a.projections==b.projections}
pub fn same_summaries(a:&Report,b:&Report)->bool{a.summaries==b.summaries}
/// Compare reachable local control projections with an already USC-validated trace.
/// This is a necessary condition, not a universal correspondence proof.
pub(crate) fn check_trace(r:&Report,t:&[crate::exceptional_machine::TraceStep],b:&mut usize)->Result<(),Diagnostic>{use crate::exceptional_machine::PanicState;for s in t{charge(b,1+s.active.len()+s.continuations.len())?;if let Some(end)=s.terminal{let allowed=match end{PanicState::Finished=>r.main.returned,PanicState::Unhandled=>r.main.unhandled,PanicState::Aborted=>r.main.aborted,_=>false};if !allowed{return Err(bad())}}else{let p=Projection{pc:s.block,ip:s.instruction,pending:s.pending,active:s.active.clone(),running:s.continuations.iter().map(|&(c,x)|(c,Reason::from(x))).collect()};if !r.projections.contains(&p){return Err(bad())}}}Ok(())}
/// Temporary ownership protocol for diagnostic event producers. No runtime event integration yet.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Temporary{Created,Registered,Protected,Committed,Transferred,Released,Aborted}
pub fn temporary_transition(from:Temporary,to:Temporary)->Result<(),Diagnostic>{use Temporary::*;if matches!((from,to),(Created,Registered|Aborted)|(Registered,Protected|Committed|Aborted)|(Protected,Protected|Committed|Aborted)|(Committed,Transferred)|(Transferred,Released)){Ok(())}else{Err(bad())}}

fn entry(k:&Key)->Local{Local{pc:k.entry,ip:0,pending:k.pending,slots:k.slots.clone(),active:vec![],running:vec![]}}
fn matches_step(x:&Local,s:&crate::exceptional_machine::TraceStep)->bool{x.pc==s.block&&x.ip==s.instruction&&x.pending==s.pending&&x.active==s.active&&x.running.iter().map(|v|(v.0,v.3.raw())).eq(s.continuations.iter().copied())&&s.managed_slots.iter().all(|&v|x.slots.get(v).is_some_and(|x|x&H!=0))}
/// Relational candidates retain the entire suspended caller chain.
/// Terminal witnesses are derived from local transfer, not global summaries.
pub fn check_transitions(r:&Report,t:&[crate::exceptional_machine::TraceStep],b:&mut usize)->Result<(),Diagnostic>{check_paths(r,t,b,None)}
fn check_paths(r:&Report,t:&[crate::exceptional_machine::TraceStep],b:&mut usize,live:Option<(&Mir,&LiveMap,Option<&crate::independent_exceptional::Outcome>)>)->Result<(),Diagnostic>{
 use crate::exceptional_machine::PanicState;
 if t.len()<2{return Err(bad())}
 for (i,s) in t.iter().enumerate(){charge(b,1)?;if s.sequence!=i||s.terminal.is_some()!=(i+1==t.len()){return Err(bad())}if s.terminal.is_some(){if s.depth!=0||s.pending||s.block!=0||s.instruction!=0||!s.active.is_empty()||!s.continuations.is_empty()||!s.managed_slots.is_empty()||!s.frame_roots.is_empty()||!s.frame_ids.is_empty()||!s.cleanup_ids.is_empty()||!s.resume_ids.is_empty()||!s.frame_handles.is_empty()||!s.allocations.is_empty()||!s.resource_events.is_empty()||!s.safepoints.is_empty()||!s.lifecycle_events.is_empty()||!s.ownership_events.is_empty()||!s.allocation_attempts.is_empty()||s.resource_failure.is_some()||s.allocation_failure.is_some()||s.rollback.is_some(){return Err(bad())}}else if s.depth==0{return Err(bad())}}
 check_trace(r,t,b)?;
 let main=r.summaries.keys().find(|k|k.entry==0&&!k.pending&&k.slots.iter().all(|&v|v==U)).ok_or_else(bad)?;
 let mut paths=BTreeSet::from([vec![(main.clone(),entry(main))]]);
 paths.retain(|p|t[0].depth==1&&matches_step(&p[0].1,&t[0]));
 if let Some((m,l,concrete))=live{paths=filter_roots(m,r,paths,&t[0],l,concrete,b)?;}
 for s in &t[1..]{let mut next=BTreeSet::new();for mut path in paths{charge(b,1+path.len())?;
 let top=path.last().ok_or_else(bad)?.clone();
 if let Some(end)=s.terminal{let flag=|p:&(Key,Local)|r.terminals.get(p).is_some_and(|x|match end{PanicState::Finished=>x.returned,PanicState::Unhandled=>x.unhandled,PanicState::Aborted=>x.aborted,_=>false});if flag(&top)&&(end==PanicState::Aborted||end==PanicState::Unhandled||path.len()==1)&&path.iter().all(flag){next.insert(path);}continue}
 if s.depth>path.len()+1{return Err(bad())}
 if s.depth==path.len()+1{if let Some(keys)=r.calls.get(&top){for k in keys{charge(b,1+k.slots.len()+path.len())?;let x=entry(k);if matches_step(&x,s){let mut p=path.clone();p.push((k.clone(),x));next.insert(p);}}}continue}
 let returned_to_caller=s.depth<path.len();let mut exceptional=false;let mut normal=true;
 if s.depth<path.len(){let end=r.terminals.get(&top).copied().unwrap_or_default();exceptional=s.pending&&end.unhandled;normal=end.returned&&s.depth+1==path.len();if !exceptional&&!normal{continue}if exceptional&&path[s.depth..path.len()-1].iter().any(|p|!r.terminals.get(p).is_some_and(|x|x.unhandled)){continue}path.truncate(s.depth);}
 let caller=path.pop().ok_or_else(bad)?;
 if let Some(states)=r.edges.get(&caller){for x in states{charge(b,1+x.slots.len()+path.len())?;let is_exceptional=r.exceptional_edges.get(&caller).is_some_and(|v|v.contains(x));if returned_to_caller && ((is_exceptional&&!exceptional)||(!is_exceptional&&!normal)){continue}if matches_step(x,s){let mut p=path.clone();p.push((caller.0.clone(),x.clone()));next.insert(p);}}}
 }if next.is_empty(){return Err(bad())}paths=if let Some((m,l,concrete))=live{if s.terminal.is_none(){filter_roots(m,r,next,s,l,concrete,b)?}else{next}}else{next};}Ok(())
}

// Context-keyed may-liveness over the final canonical graph. Exceptional edges
// do not kill destinations: a failing instruction need not commit its write.
type Node=(Key,Local);
type LiveMap=BTreeMap<Node,BTreeSet<usize>>;
fn live_graph(m:&Mir,r:&Report,b:&mut usize)->Result<LiveMap,Diagnostic>{
 let mut live=LiveMap::new();let mut pred=BTreeMap::<Node,Vec<(Node,Option<usize>)>>::new();
 for (k,x) in r.edges.keys().chain(r.calls.keys()).chain(r.terminals.keys()){
  charge(b,1+k.slots.len()+x.slots.len())?;live.entry((k.clone(),x.clone())).or_default();
 }
 for ((k,x),targets) in &r.edges{let d=m.blocks[x.pc].instructions.get(x.ip).and_then(|i|mir::operands(i).1);
  for y in targets{charge(b,1+k.slots.len()+x.slots.len()+y.slots.len())?;let dest=(k.clone(),y.clone());live.entry(dest.clone()).or_default();
   let exceptional=r.exceptional_edges.get(&(k.clone(),x.clone())).is_some_and(|v|v.contains(y));
   pred.entry(dest).or_default().push(((k.clone(),x.clone()),if exceptional{None}else{d}));
  }
 }
 let mut work=VecDeque::new();
 for ((k,x),values) in &mut live{let block=&m.blocks[x.pc];let mut uses=if let Some(i)=block.instructions.get(x.ip){mir::operands(i).0}else{match block.term.as_ref(){Some(Term::Branch(v,_,_)|Term::ReturnValue(v))=>vec![*v],_=>vec![]}};
  for (_,_,_,reason) in &x.running{match reason{Reason::Return(Some(v))|Reason::ResultPropagation(v)=>uses.push(*v),_=>{}}}
  charge(b,1+uses.len())?;for v in uses{if values.insert(v){work.push_back(((k.clone(),x.clone()),v));}}
 }
 while let Some((node,v))=work.pop_front(){charge(b,1+node.0.slots.len()+node.1.slots.len())?;if let Some(ps)=pred.get(&node){for (p,kill) in ps{charge(b,1+p.0.slots.len()+p.1.slots.len())?;if *kill!=Some(v)&&live.get_mut(p).ok_or_else(bad)?.insert(v){work.push_back((p.clone(),v));}}}}
 Ok(live)
}
/// Diagnostic summary of context-sensitive live slots (union only for display).
pub fn exceptional_live_slots(m:&Mir,r:&Report,b:&mut usize)->Result<BTreeMap<(usize,usize),BTreeSet<usize>>,Diagnostic>{let mut result=BTreeMap::<_,BTreeSet<_>>::new();for ((_,x),slots) in live_graph(m,r,b)?{charge(b,1+slots.len())?;result.entry((x.pc,x.ip)).or_default().extend(slots);}Ok(result)}
fn filter_roots(m:&Mir,r:&Report,paths:BTreeSet<Vec<Node>>,s:&crate::exceptional_machine::TraceStep,l:&LiveMap,concrete:Option<&crate::independent_exceptional::Outcome>,b:&mut usize)->Result<BTreeSet<Vec<Node>>,Diagnostic>{
 if s.frame_handles.len()!=s.depth||s.frame_roots.len()!=s.depth{return Err(bad())}
 let mut accepted=BTreeSet::new();
 'candidate:for path in paths{charge(b,1+path.len())?;for (level,node) in path.iter().enumerate(){let x=&node.1;let kinds=concrete.and_then(|c|c.kinds.get(s.sequence)).and_then(|f|f.get(level));if concrete.is_some(){let Some(kinds)=kinds else{return Err(bad())};charge(b,kinds.len())?;if kinds.len()!=x.slots.len()||kinds.iter().zip(&x.slots).any(|(&c,&a)|c&a==0){continue 'candidate}}let mut required=BTreeSet::new();
  if level+1==path.len(){required.extend(l.get(node).ok_or_else(bad)?.iter().copied());}
  else if let Some(targets)=r.edges.get(node){for y in targets{let exceptional=r.exceptional_edges.get(node).is_some_and(|v|v.contains(y));for &v in l.get(&(node.0.clone(),y.clone())).ok_or_else(bad)?{charge(b,1)?; // A call destination is not yet committed.
    if exceptional||m.blocks[x.pc].instructions.get(x.ip).and_then(|i|mir::operands(i).1)!=Some(v){required.insert(v);}
  }}}
  for (_,_,_,reason) in &x.running{match reason{Reason::Return(Some(v))|Reason::ResultPropagation(v)=>{required.insert(*v);},_=>{}}}
  for v in required{charge(b,1+s.frame_handles[level].len()+s.frame_roots[level].len())?;if kinds.map_or_else(||x.slots.get(v)==Some(&H),|k|k.get(v)==Some(&H)){let mut handles=s.frame_handles[level].iter().filter(|(slot,_)|*slot==v);let Some(&(_,h))=handles.next()else{continue 'candidate};if handles.next().is_some()||!s.frame_roots[level].contains(&v){continue 'candidate}for e in &s.safepoints{charge(b,1+e.roots.len()+e.survivors.len())?;if !e.roots.contains(&h)||!e.survivors.contains(&h){continue 'candidate}}}}
 }accepted.insert(path);}
 if accepted.is_empty(){return Err(bad())}Ok(accepted)
}
/// Opt-in relational root check; only definitely managed abstract slots are
/// required. Joined slot masks and resource-failure paths remain incomplete.
pub fn check_exceptional_roots(m:&Mir,r:&Report,t:&[crate::exceptional_machine::TraceStep],b:&mut usize)->Result<(),Diagnostic>{let live=live_graph(m,r,b)?;check_paths(r,t,b,Some((m,&live,None)))}

/// Concrete refinement is used only with an independently replayed outcome.
pub(crate) fn check_refined_roots(m:&Mir,r:&Report,t:&[crate::exceptional_machine::TraceStep],c:&crate::independent_exceptional::Outcome,b:&mut usize)->Result<(),Diagnostic>{let live=live_graph(m,r,b)?;check_paths(r,t,b,Some((m,&live,Some(c))))}

/// A finite abstract-graph certificate, not a proof of runtime refinement.
/// Private fields prevent accidental construction by callers; the checker still
/// treats every field as untrusted. Both solvers share the local transfer rules.
pub struct EcpCertificate { graph: Report, live: LiveMap }
pub fn ecp_certificate(m:&Mir,limit:usize)->Result<EcpCertificate,Diagnostic>{
 let mut b=limit.min(20_000_000);let graph=saturate_budget(m,&mut b)?;
 let live=live_graph(m,&graph,&mut b)?;Ok(EcpCertificate{graph,live})
}
/// Check local stack invariants and backward liveness inequalities, then replay
/// canonical graph construction. No claim of universal concrete completeness.
pub fn ecp_check(m:&Mir,c:&EcpCertificate,limit:usize)->Result<usize,Diagnostic>{
 let mut b=limit.min(20_000_000);let r=&c.graph;
 let expected=saturate_budget(m,&mut b)?;
 if r.complete||!same_graph(r,&expected){return Err(bad())}
 for ((k,x),targets) in &r.edges {
  charge(&mut b,1+x.slots.len()+x.active.len()+x.running.len())?;
  let block=&m.blocks[x.pc];let inst=block.instructions.get(x.ip);
  let before=c.live.get(&(k.clone(),x.clone())).ok_or_else(bad)?;
  for y in targets {
   charge(&mut b,1+y.slots.len()+y.active.len()+y.running.len())?;
   let exceptional=r.exceptional_edges.get(&(k.clone(),x.clone())).is_some_and(|v|v.contains(y));
   let after=c.live.get(&(k.clone(),y.clone())).ok_or_else(bad)?;
   let kill=if exceptional{None}else{inst.and_then(|i|mir::operands(i).1)};
   for v in after{charge(&mut b,1)?;if kill!=Some(*v)&&!before.contains(v){return Err(bad())}}
   if !exceptional {match inst {
    Some(Inst::PushCleanup(id))=>{let mut a=x.active.clone();a.push(*id);if y.active!=a||y.running!=x.running{return Err(bad())}},
    Some(Inst::RunCleanup(id)|Inst::RunCleanupExit(id,_))=>{let mut a=x.active.clone();if a.pop()!=Some(*id)||y.active!=a||y.running.len()!=x.running.len()+1||!y.running.starts_with(&x.running)||y.running.last().map(|z|z.0)!=Some(*id){return Err(bad())}},
    _=>{}
   }}
  }
 }
 // Seed obligations are checked separately from edge propagation.
 for ((_,x),slots) in &c.live {
  charge(&mut b,1+slots.len()+x.running.len())?;
  let block=&m.blocks[x.pc];let uses=if let Some(i)=block.instructions.get(x.ip){mir::operands(i).0}else{match block.term.as_ref(){Some(Term::Branch(v,_,_)|Term::ReturnValue(v))=>vec![*v],_=>vec![]}};
  for v in uses{charge(&mut b,1)?;if !slots.contains(&v){return Err(bad())}}
  for (_,_,_,reason) in &x.running{if let Reason::Return(Some(v))|Reason::ResultPropagation(v)=reason{if !slots.contains(v){return Err(bad())}}}
 }
 let live=live_graph(m,&expected,&mut b)?;
 if live!=c.live{return Err(bad())}Ok(b)
}
#[cfg(test)]
#[test]
fn ecp_certificate_mutations(){
 let m=mir::lower(b"fn main(){defer{print(1)};panic(\"x\")}").unwrap();
 let mut c=ecp_certificate(&m,2_000_000).unwrap();
 let remaining=ecp_check(&m,&c,2_000_000).unwrap();let used=2_000_000-remaining;
 assert_eq!(ecp_check(&m,&c,used).unwrap(),0);assert!(ecp_check(&m,&c,used-1).is_err());
 let key=c.graph.exceptional_edges.keys().next().unwrap().clone();c.graph.exceptional_edges.remove(&key);
 assert!(ecp_check(&m,&c,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn ecp_liveness_certificate_mutation(){
 let m=mir::lower(b"fn f()->String{defer{print(1)};return \"x\"}\nfn main(){print(f())}").unwrap();
 let mut c=ecp_certificate(&m,2_000_000).unwrap();ecp_check(&m,&c,2_000_000).unwrap();
 let (node,slot)=c.live.iter().find_map(|(n,s)|s.iter().next().map(|v|((*n).clone(),*v))).unwrap();
 c.live.get_mut(&node).unwrap().remove(&slot);assert!(ecp_check(&m,&c,2_000_000).is_err());
}

/// Independent finite single-frame transition checker. No ESL transfer or saturation calls.
/// Rejects unsupported instructions even in unreachable blocks. Not a universal proof.
pub fn its_check(m:&Mir,c:&EcpCertificate,limit:usize)->Result<usize,Diagnostic>{
 let mut b=limit.min(20_000_000);mir::verify_with_budget(m,&mut b)?;
 for block in &m.blocks{charge(&mut b,1)?;for i in &block.instructions{charge(&mut b,1)?;if !matches!(i,Inst::Const(..)|Inst::Copy(..)|Inst::Print(..)|Inst::Text(..)|Inst::PushCleanup(..)|Inst::RunCleanup(..)|Inst::RunCleanupExit(..)|Inst::Panic(..)|Inst::Assert(..)){return Err(bad())}}}
 let k=Key{entry:0,pending:false,slots:vec![U;m.slots.len()]};
 let mut q=VecDeque::from([Local{pc:0,ip:0,pending:false,slots:k.slots.clone(),active:vec![],running:vec![]}]);
 let mut seen=BTreeSet::new();let mut edges=BTreeMap::<Node,BTreeSet<Local>>::new();let mut exceptional=edges.clone();let mut terminals=BTreeMap::<Node,Summary>::new();let mut summary=Summary::default();
 while let Some(x)=q.pop_front(){charge(&mut b,1+x.slots.len()+x.active.len()+x.running.len())?;if !seen.insert(x.clone()){continue}
 let node=(k.clone(),x.clone());let mut next=Vec::new();let mut end=Summary::default();let block=&m.blocks[x.pc];let mut y=x.clone();
 // Independent unwind relation: discard interrupted continuations, dispatch top active cleanup.
 let unwind_state=|mut s:Local|->Option<Local>{s.pending=true;s.running.clear();let id=s.active.pop()?;s.running.push((id,None,s.active.len(),Reason::Unwind));s.pc=id;s.ip=0;Some(s)};
 if let Some(i)=block.instructions.get(x.ip){
 if matches!(i,Inst::Panic(..)|Inst::Assert(..)){if x.pending{end.aborted=true}else if let Some(z)=unwind_state(x.clone()){next.push((z,true))}else{end.unhandled=true}}
 y.ip+=1;
 match i{
 Inst::Panic(..)=>{},
 Inst::Const(d,_)=>{y.slots[*d]=S;next.push((y,false))},
 Inst::Text(d,_)=>{summary.resource_failure=true;y.slots[*d]=H;next.push((y,false))},
 Inst::Copy(d,a)=>{y.slots[*d]=x.slots[*a];next.push((y,false))},
 Inst::Print(..)|Inst::Assert(..)=>next.push((y,false)),
 Inst::PushCleanup(id)=>{if y.active.contains(id){return Err(bad())}y.active.push(*id);next.push((y,false))},
 Inst::RunCleanup(id)|Inst::RunCleanupExit(id,_)=>{if y.active.pop()!=Some(*id){return Err(bad())}let reason=match i{Inst::RunCleanupExit(_,CleanupReason::Normal)=>Reason::Normal,Inst::RunCleanupExit(_,CleanupReason::Return(v))=>Reason::Return(*v),Inst::RunCleanupExit(_,CleanupReason::ResultPropagation(v))=>Reason::ResultPropagation(*v),Inst::RunCleanupExit(_,CleanupReason::Unwind)=>return Err(bad()),_=>Reason::Normal};y.running.push((*id,Some((y.pc,y.ip)),y.active.len(),reason));y.pc=*id;y.ip=0;next.push((y,false))},
 _=>return Err(bad())}
 }else{match block.term.as_ref().ok_or_else(bad)?{
 Term::Jump(t)=>{y.pc=*t;y.ip=0;next.push((y,false))},
 Term::Branch(_,a,z)=>{y.pc=*a;y.ip=0;let mut other=y.clone();other.pc=*z;next.push((y,false));next.push((other,false))},
 Term::CleanupEnd=>{let (_,resume,base,reason)=y.running.pop().ok_or_else(bad)?;if y.active.len()!=base{return Err(bad())}if let Some((pc,ip))=resume{if reason==Reason::Unwind{return Err(bad())}y.pc=pc;y.ip=ip;next.push((y,false))}else{if reason!=Reason::Unwind||!y.pending{return Err(bad())}if let Some(z)=unwind_state(y){next.push((z,true))}else{end.unhandled=true}}},
 Term::Return|Term::ReturnValue(_)=>{if !y.active.is_empty()||!y.running.is_empty(){return Err(bad())}end.returned=true;end.return_mask=match block.term.as_ref().unwrap(){Term::ReturnValue(v)=>y.slots[*v],_=>S};}
 }}
 if end!=Summary::default(){summary.merge(end);terminals.insert(node.clone(),end);}
 for (z,is_exceptional) in next{charge(&mut b,1+z.slots.len()+z.active.len()+z.running.len())?;edges.entry(node.clone()).or_default().insert(z.clone());if is_exceptional{exceptional.entry(node.clone()).or_default().insert(z.clone());}q.push_back(z);}
 }
 let r=&c.graph;charge(&mut b,1+r.edges.len()+r.exceptional_edges.len()+r.terminals.len()+r.summaries.len())?;
 if r.complete||!r.calls.is_empty()||r.edges!=edges||r.exceptional_edges!=exceptional||r.terminals!=terminals||r.main!=summary||r.summaries!=BTreeMap::from([(k,summary)]){return Err(bad())}Ok(b)
}
#[cfg(test)]
#[test]
fn its_independent_panic(){
 for source in ["fn main(){defer{print(1)};panic(\"x\")}","fn main(){defer{panic(\"y\")};panic(\"x\")}","fn main(){defer{print(1)};return}"]{
 let m=mir::lower(source.as_bytes()).unwrap();let mut c=ecp_certificate(&m,2_000_000).unwrap();let used=2_000_000-its_check(&m,&c,2_000_000).unwrap();assert_eq!(its_check(&m,&c,used).unwrap(),0);assert!(its_check(&m,&c,used-1).is_err());let key=c.graph.edges.keys().next().unwrap().clone();c.graph.edges.remove(&key);assert!(its_check(&m,&c,2_000_000).is_err());}
}
#[cfg(test)]
#[test]
fn its_exceptional_mutation_and_scope(){
 let m=mir::lower(b"fn main(){defer{print(1)};panic(\"x\")}").unwrap();let mut c=ecp_certificate(&m,2_000_000).unwrap();its_check(&m,&c,2_000_000).unwrap();c.graph.exceptional_edges.clear();assert!(its_check(&m,&c,2_000_000).is_err());
 let m=mir::lower(b"fn f()->Int{return 1}\nfn main(){print(f())}").unwrap();let c=ecp_certificate(&m,2_000_000).unwrap();assert!(its_check(&m,&c,2_000_000).is_err());
}

/// Validate a finite single-frame certificate without invoking ESL saturation
/// or its backward liveness solver. Check least liveness by synchronous iteration.
/// Resource-failure transitions and concrete runtime roots are not proved here.
pub fn ipv_check(m:&Mir,c:&EcpCertificate,limit:usize)->Result<usize,Diagnostic>{
 let mut b=its_check(m,c,limit)?;
 let r=&c.graph;
 let mut nodes=BTreeSet::<Node>::new();
 for (k,x) in r.edges.keys().chain(r.terminals.keys()){
  charge(&mut b,1+k.slots.len()+x.slots.len())?;nodes.insert((k.clone(),x.clone()));
 }
 for ((k,_),ys) in &r.edges{for y in ys{charge(&mut b,1+k.slots.len()+y.slots.len())?;nodes.insert((k.clone(),y.clone()));}}
 let mut roots=BTreeMap::<(usize,usize),BTreeSet<usize>>::new();
 let mut projections=BTreeSet::new();let mut seeds=LiveMap::new();
 for (k,x) in &nodes{
  charge(&mut b,1+k.slots.len()+x.slots.len()+x.active.len()+x.running.len())?;
  let root=roots.entry((x.pc,x.ip)).or_default();
  for (v,mask) in x.slots.iter().enumerate(){if mask&H!=0{root.insert(v);}}
  projections.insert(Projection{pc:x.pc,ip:x.ip,pending:x.pending,active:x.active.clone(),running:x.running.iter().map(|z|(z.0,z.3)).collect()});
  let block=&m.blocks[x.pc];
  // Explicit operand seeds for the ITS whitelist, not mir::operands.
  let mut uses=BTreeSet::new();
  if let Some(i)=block.instructions.get(x.ip){match i{
   Inst::Copy(_,v)|Inst::Print(v)|Inst::Assert(v,_)=>{uses.insert(*v);},
   Inst::RunCleanupExit(_,CleanupReason::Return(Some(v))|CleanupReason::ResultPropagation(v))=>{uses.insert(*v);},
   Inst::Const(..)|Inst::Text(..)|Inst::PushCleanup(..)|Inst::RunCleanup(..)|Inst::RunCleanupExit(..)|Inst::Panic(..)=>{},
   _=>return Err(bad())
  }}else if let Some(Term::Branch(v,_,_)|Term::ReturnValue(v))=block.term.as_ref(){uses.insert(*v);}
  for (_,_,_,reason) in &x.running{if let Reason::Return(Some(v))|Reason::ResultPropagation(v)=reason{uses.insert(*v);}}
  charge(&mut b,uses.len())?;seeds.insert((k.clone(),x.clone()),uses);
 }
 if roots!=r.root_obligations||projections!=r.projections{return Err(bad())}
 let mut live=seeds.clone();
 loop{
  let mut next=seeds.clone();
  for ((k,x),ys) in &r.edges{
   let kill=match m.blocks[x.pc].instructions.get(x.ip){Some(Inst::Const(d,_)|Inst::Text(d,_)|Inst::Copy(d,_))=>Some(*d),_=>None};
   let dest=next.get_mut(&(k.clone(),x.clone())).ok_or_else(bad)?;
   for y in ys{
    let values=live.get(&(k.clone(),y.clone())).ok_or_else(bad)?;
    charge(&mut b,1+k.slots.len()+x.slots.len()+y.slots.len()+values.len())?;
    let exceptional=r.exceptional_edges.get(&(k.clone(),x.clone())).is_some_and(|s|s.contains(y));
    dest.extend(values.iter().copied().filter(|v|exceptional||kill!=Some(*v)));
   }
  }
  charge(&mut b,1+nodes.len())?;
  if next==live{break}live=next;
 }
 if live!=c.live{return Err(bad())}Ok(b)
}
#[cfg(test)]
#[test]
fn ipv_root_projection_differential(){
 let m=mir::lower(b"fn main(){let x=\"hello\";defer{print(x)};panic(\"x\")}").unwrap();
 let mut c=ecp_certificate(&m,2_000_000).unwrap();let used=2_000_000-ipv_check(&m,&c,2_000_000).unwrap();
 assert_eq!(ipv_check(&m,&c,used).unwrap(),0);assert!(ipv_check(&m,&c,used-1).is_err());
 c.graph.root_obligations.clear();assert!(its_check(&m,&c,2_000_000).is_ok());assert!(ipv_check(&m,&c,2_000_000).is_err());
 let mut c=ecp_certificate(&m,2_000_000).unwrap();c.graph.projections.clear();assert!(its_check(&m,&c,2_000_000).is_ok());assert!(ipv_check(&m,&c,2_000_000).is_err());
}
#[cfg(test)]
#[test]
fn ipv_liveness_and_scope(){
 let m=mir::lower(b"fn main(){defer{print(1)};panic(\"x\")}").unwrap();let mut c=ecp_certificate(&m,2_000_000).unwrap();ipv_check(&m,&c,2_000_000).unwrap();
 let (node,v)=c.live.iter().find_map(|(n,s)|s.iter().next().map(|v|(n.clone(),*v))).unwrap();c.live.get_mut(&node).unwrap().remove(&v);
 assert!(its_check(&m,&c,2_000_000).is_ok());assert!(ipv_check(&m,&c,2_000_000).is_err());
 let m=mir::lower(b"fn f()->Int{return 1}\nfn main(){print(f())}").unwrap();let c=ecp_certificate(&m,2_000_000).unwrap();assert!(ipv_check(&m,&c,2_000_000).is_err());
}
