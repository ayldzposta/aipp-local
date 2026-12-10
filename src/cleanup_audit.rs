//! Diagnostic lifecycle ledger and independently derived slot obligations.
//! Control projection is checked first by the exceptional replay engine.
use crate::{Diagnostic,mir::{self,Mir,Inst,Term,InstructionSite,CleanupReason},exceptional_machine::{TraceStep,PanicState}};
use std::collections::BTreeSet;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Lifecycle { Registered, Executing, Completed, Interrupted, Aborted }
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Registration { pub frame:usize,pub registration:usize,pub cleanup:usize,pub sequence:usize,pub site:InstructionSite }
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct LifecycleEvent { pub sequence:usize,pub site:InstructionSite,pub from:Option<Lifecycle>,pub to:Lifecycle,pub reason:Option<CleanupReason> }
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct RuntimeLifecycleEvent { pub frame:usize,pub registration:usize,pub cleanup:usize,pub ordinal:usize,pub event:LifecycleEvent }
#[derive(Clone,Debug)]
pub struct Instance { pub frame:usize,pub registration:usize,pub cleanup:usize,pub state:Lifecycle,pub history:Vec<Lifecycle>,pub provenance:Registration,pub events:Vec<LifecycleEvent> }
#[derive(Debug,Default)]
pub struct Ledger { pub frames:usize,pub instances:Vec<Instance>,pub root_checks:usize,pub temporary_sites:usize, expected_registrations:usize, expected:Vec<Registration>, sealed_events:Vec<Vec<LifecycleEvent>>, audited:bool, sealed_metadata:Option<(usize,usize,usize)> }
#[derive(Default)]
struct Activation { id:usize, roots:BTreeSet<usize>, slots:Vec<crate::independent_liveness::SlotState>, active:Vec<usize>, running:Vec<usize>, dest:Option<usize> }
fn invalid()->Diagnostic{Diagnostic{code:"MIR002",start:0,end:0,message:"invalid cleanup lifecycle or root obligation"}}
fn charge(b:&mut usize,n:usize)->Result<(),Diagnostic>{*b=b.checked_sub(n).ok_or(Diagnostic{code:"SRA001",start:0,end:0,message:"cleanup audit budget exceeded"})?;Ok(())}
fn managed(m:&Mir,v:usize)->bool{m.slots.get(v).is_some_and(|t|!matches!(t,crate::semantic::Type::Int|crate::semantic::Type::Bool|crate::semantic::Type::Decimal|crate::semantic::Type::Unit))}
fn transition(x:&mut Instance,next:Lifecycle,s:&TraceStep,reason:Option<CleanupReason>,events:&mut Vec<RuntimeLifecycleEvent>)->Result<(),Diagnostic>{
 if !matches!((x.state,next),(Lifecycle::Registered,Lifecycle::Executing|Lifecycle::Aborted)|(Lifecycle::Executing,Lifecycle::Completed|Lifecycle::Interrupted|Lifecycle::Aborted)){return Err(invalid())}x.events.push(LifecycleEvent{sequence:s.sequence,site:InstructionSite{block:s.block,instruction:s.instruction},from:Some(x.state),to:next,reason});events.push(RuntimeLifecycleEvent{frame:x.frame,registration:x.registration,cleanup:x.cleanup,ordinal:events.len(),event:x.events.last().unwrap().clone()});x.state=next;x.history.push(next);Ok(())
}
fn finish(l:&mut Ledger,ids:&mut Vec<usize>,state:Lifecycle,s:&TraceStep,events:&mut Vec<RuntimeLifecycleEvent>)->Result<(),Diagnostic>{for id in ids.drain(..){transition(&mut l.instances[id],state,s,None,events)?;}Ok(())}
fn dispatch(l:&mut Ledger,f:&mut Activation,t:usize,s:&TraceStep,reason:CleanupReason,events:&mut Vec<RuntimeLifecycleEvent>)->Result<(),Diagnostic>{let id=f.active.pop().ok_or_else(invalid)?;let x=&mut l.instances[id];if x.cleanup!=t||x.state!=Lifecycle::Registered{return Err(invalid())}transition(x,Lifecycle::Executing,s,Some(reason),events)?;f.running.push(id);Ok(())}
/// IDs are reconstructed from validated transitions, not supplied by the trace.
/// This is a slot-level must-root analysis, not a heap identity certificate.
pub fn audit(m:&Mir,t:&[TraceStep],limit:usize)->Result<Ledger,Diagnostic>{
 audit_budget(m,t,&mut limit.min(20_000_000))
}
pub(crate) fn audit_budget(m:&Mir,t:&[TraceStep],budget:&mut usize)->Result<Ledger,Diagnostic>{
 crate::exceptional_machine::audit_trace_budget(m,t,budget)?;replay(m,t,budget,false)
}
// Only called after resource_accounting has validated the control prefix.
pub(crate) fn replay_failure_validated(m:&Mir,t:&[TraceStep],budget:&mut usize)->Result<Ledger,Diagnostic>{replay(m,t,budget,true)}
fn replay(m:&Mir,t:&[TraceStep],budget:&mut usize,failure:bool)->Result<Ledger,Diagnostic>{
 let mut expected=Vec::new();
 for s in t.iter().filter(|s|s.terminal.is_none()){charge(budget,1)?;if let Some(Inst::PushCleanup(c))=m.blocks[s.block].instructions.get(s.instruction){expected.push(Registration{frame:*s.frame_ids.last().ok_or_else(invalid)?,registration:expected.len(),cleanup:*c,sequence:s.sequence,site:InstructionSite{block:s.block,instruction:s.instruction}});}}
 let expected_registrations=expected.len();
 let maps=Some(crate::independent_liveness::solve(m,budget)?);let mut l=Ledger{frames:1,expected_registrations,expected,..Ledger::default()};let mut stack=vec![Activation{slots:vec![crate::independent_liveness::SlotState::UNINITIALIZED;m.slots.len()],..Activation::default()}];
 for (index,s) in t.iter().enumerate().take(if failure{t.len()}else{t.len()-1}){let n=t.get(index+1);charge(budget,1+stack.len())?;
  if stack.len()!=s.depth||s.frame_ids.len()!=s.depth||s.cleanup_ids.len()!=s.depth||s.resume_ids.len()!=s.depth{return Err(invalid())}
  for (level,f) in stack.iter_mut().enumerate(){charge(budget,1+f.roots.len())?;if s.frame_ids[level]!=f.id||s.cleanup_ids[level]!=f.active||s.resume_ids[level]!=f.running{return Err(invalid())}
   // Dead slots may have been pruned at any earlier collection. Never derive a
   // positive obligation from a trace snapshot. Cleanup operands are pinned by maps.
   for v in &f.roots{l.root_checks+=1;if !s.frame_roots[level].contains(v){return Err(invalid())}}
  }
  let mut expected_events=Vec::new();
  let b=&m.blocks[s.block];let inst=b.instructions.get(s.instruction);
  let abort=n.is_none()&&failure||n.is_some_and(|n|n.terminal==Some(PanicState::Aborted));
  let panics=abort||(!s.pending&&n.is_some_and(|n|n.pending||n.terminal==Some(PanicState::Unhandled)));
  let f=stack.last_mut().ok_or_else(invalid)?;
  // Allow conservative pruning at the current site before the next observation.
  if !s.pending&&s.continuations.is_empty(){if let Some(ref maps)=maps{f.roots.retain(|v|maps[s.block][s.instruction].binary_search(v).is_ok());}}
  if !panics {if let Some(i)=inst{match i{
   Inst::PushCleanup(c)=>{let id=l.instances.len();l.instances.push(Instance{frame:f.id,registration:id,cleanup:*c,state:Lifecycle::Registered,history:vec![Lifecycle::Registered],provenance:Registration{frame:f.id,registration:id,cleanup:*c,sequence:s.sequence,site:InstructionSite{block:s.block,instruction:s.instruction}},events:vec![LifecycleEvent{sequence:s.sequence,site:InstructionSite{block:s.block,instruction:s.instruction},from:None,to:Lifecycle::Registered,reason:None}]});f.active.push(id);let x=&l.instances[id];expected_events.push(RuntimeLifecycleEvent{frame:x.frame,registration:id,cleanup:*c,ordinal:expected_events.len(),event:x.events[0].clone()});},
   Inst::RunCleanup(c)|Inst::RunCleanupExit(c,_)=>dispatch(&mut l,f,*c,s,match i{Inst::RunCleanupExit(_,r)=>*r,_=>CleanupReason::Normal},&mut expected_events)?,
   Inst::Invoke(d,_,args,_)=>{let mut child=Activation{id:l.frames,dest:*d,slots:vec![crate::independent_liveness::SlotState::UNINITIALIZED;m.slots.len()],..Activation::default()};l.frames+=1;for(p,a)in args{child.slots[*p]=f.slots[*a];if f.roots.contains(a)||managed(m,*p){child.roots.insert(*p);}}if !s.pending&&s.continuations.is_empty(){if let Some(ref maps)=maps{f.roots.retain(|v|maps[s.block][s.instruction+1].binary_search(v).is_ok());}}stack.push(child);},
   _=>{crate::independent_liveness::transfer(m,i,&mut f.slots);let (_,d)=mir::operands(i);if let Some(d)=d{if f.slots[d].may_managed(){f.roots.insert(d);}else{f.roots.remove(&d);}}if matches!(i,Inst::List(..)|Inst::Wrap(..)|Inst::Record(..)|Inst::Enum(..)|Inst::FileOpen(..)|Inst::FileRead(..)){l.temporary_sites+=1;}},
  }}else{match b.term.as_ref().ok_or_else(invalid)?{
   Term::CleanupEnd=>{let id=f.running.pop().ok_or_else(invalid)?;transition(&mut l.instances[id],Lifecycle::Completed,s,s.continuations.last().map(|(_,r)|*r),&mut expected_events)?;},
   Term::Return|Term::ReturnValue(_)=>{let retired=stack.pop().ok_or_else(invalid)?;if !retired.active.is_empty()||!retired.running.is_empty(){return Err(invalid())}if let (Some(d),Some(parent))=(retired.dest,stack.last_mut()){parent.slots[d]=crate::independent_liveness::typed_state(&m.slots[d]);if managed(m,d){parent.roots.insert(d);}}},_=>{}
  }}}
  if abort{for f in &mut stack{finish(&mut l,&mut f.active,Lifecycle::Aborted,s,&mut expected_events)?;finish(&mut l,&mut f.running,Lifecycle::Aborted,s,&mut expected_events)?;}stack.clear();}
  else if panics || (s.pending&&matches!(b.term.as_ref(),Some(Term::CleanupEnd))&&inst.is_none()&&s.continuations.last().is_some_and(|(_,r)|*r==mir::CleanupReason::Unwind)){
   loop{let Some(f)=stack.last_mut()else{break};finish(&mut l,&mut f.running,Lifecycle::Interrupted,s,&mut expected_events)?;if let Some(&id)=f.active.last(){let c=l.instances[id].cleanup;dispatch(&mut l,f,c,s,CleanupReason::Unwind,&mut expected_events)?;break}stack.pop();}
  }
  charge(budget,s.lifecycle_events.len())?;if expected_events!=s.lifecycle_events{return Err(invalid())}
  if stack.len()!=n.map_or(0,|n|n.depth){return Err(invalid())}
 }
 if !stack.is_empty()||l.instances.iter().any(|x|matches!(x.state,Lifecycle::Registered|Lifecycle::Executing)){return Err(invalid())}for x in &l.instances{charge(budget,1+x.events.len())?;l.sealed_events.push(x.events.clone());}if !failure&&!t.last().ok_or_else(invalid)?.lifecycle_events.is_empty(){return Err(invalid())}l.sealed_metadata=Some((l.frames,l.root_checks,l.temporary_sites));l.audited=true;validate_terminal(&l,budget)?;Ok(l)
}

/// Check the reconstructed ledger's conservation and terminal histories.
pub fn validate_terminal(l:&Ledger,b:&mut usize)->Result<(),Diagnostic>{
 if !l.audited||l.sealed_metadata!=Some((l.frames,l.root_checks,l.temporary_sites))||l.instances.len()!=l.expected_registrations||l.expected.len()!=l.instances.len()||l.sealed_events.len()!=l.instances.len(){return Err(invalid())}
 for (id,x) in l.instances.iter().enumerate(){charge(b,1+x.history.len()+x.events.len())?;
 if x.provenance!=l.expected[id]||x.frame!=x.provenance.frame||x.registration!=x.provenance.registration||x.cleanup!=x.provenance.cleanup||x.events!=l.sealed_events[id]||x.events.len()!=x.history.len(){return Err(invalid())}
 for (i,e) in x.events.iter().enumerate(){if e.to!=x.history[i]||e.from!=i.checked_sub(1).map(|j|x.history[j])||(i>0&&e.sequence<x.events[i-1].sequence){return Err(invalid())}}
 if x.registration!=id||x.frame>=l.frames||x.history.first()!=Some(&Lifecycle::Registered)||x.history.last()!=Some(&x.state){return Err(invalid())}
 if !matches!(x.history.as_slice(),[Lifecycle::Registered,Lifecycle::Aborted]|[Lifecycle::Registered,Lifecycle::Executing,Lifecycle::Completed|Lifecycle::Interrupted|Lifecycle::Aborted]){return Err(invalid())}
 }Ok(())
}

/// Independent concrete oracle snapshots authenticate every lifecycle prefix.
/// Complete executions only; resource failure prefixes are deliberately excluded.
/// This is a bounded trace check, not a universal termination or refinement proof.
pub fn dlc_check(m:&Mir,t:&[TraceStep],output:&[u8],limit:usize)->Result<usize,Diagnostic>{
 use std::collections::BTreeMap;
 let mut b=limit.min(20_000_000);
 let r=crate::independent_exceptional::run_budget(m,&mut b)?;
 charge(&mut b,t.len())?;
 crate::independent_exceptional::compare(&r,t,output)?;
 let mut states=BTreeMap::<usize,(usize,usize,Lifecycle)>::new();
 let mut active=BTreeMap::<usize,Vec<usize>>::new();
 let mut running=active.clone();
 for (a,s) in r.steps.iter().zip(t){
  charge(&mut b,1+s.lifecycle_events.len()+states.len()+a.frame_ids.len())?;
  if a.frame_ids!=s.frame_ids||a.cleanup_ids!=s.cleanup_ids||a.resume_ids!=s.resume_ids||s.resource_failure.is_some(){return Err(invalid())}
  let mut live=BTreeSet::new();
  for (level,&f) in a.frame_ids.iter().enumerate(){
   charge(&mut b,1+a.cleanup_ids[level].len()+a.resume_ids[level].len())?;
   if active.get(&f).map(Vec::as_slice).unwrap_or(&[])!=a.cleanup_ids[level].as_slice()||running.get(&f).map(Vec::as_slice).unwrap_or(&[])!=a.resume_ids[level].as_slice(){return Err(invalid())}
   for &id in a.cleanup_ids[level].iter().chain(&a.resume_ids[level]){if !live.insert(id){return Err(invalid())}}
  }
  for (&id,&(_,_,state)) in &states{if live.contains(&id)!=matches!(state,Lifecycle::Registered|Lifecycle::Executing){return Err(invalid())}}
  for (ordinal,e) in s.lifecycle_events.iter().enumerate(){
   let v=&e.event;let id=e.registration;let f=e.frame;
   if e.ordinal!=ordinal||v.sequence!=s.sequence||v.site!=(InstructionSite{block:s.block,instruction:s.instruction})||!a.frame_ids.contains(&f){return Err(invalid())}
   match v.to{
    Lifecycle::Registered=>{
     if id!=states.len()||v.from.is_some()||v.reason.is_some()||Some(&f)!=a.frame_ids.last()||!matches!(m.blocks[a.block].instructions.get(a.instruction),Some(Inst::PushCleanup(c)) if *c==e.cleanup){return Err(invalid())}
     states.insert(id,(f,e.cleanup,Lifecycle::Registered));active.entry(f).or_default().push(id);
    },
    next=>{
     let x=states.get_mut(&id).ok_or_else(invalid)?;
     if x.0!=f||x.1!=e.cleanup||v.from!=Some(x.2){return Err(invalid())}
     match (x.2,next){
      (Lifecycle::Registered,Lifecycle::Executing)=>{if active.entry(f).or_default().pop()!=Some(id)||v.reason.is_none(){return Err(invalid())}running.entry(f).or_default().push(id);},
      (Lifecycle::Executing,Lifecycle::Completed)=>{if running.entry(f).or_default().pop()!=Some(id)||v.reason.is_none(){return Err(invalid())}},
      (Lifecycle::Executing,Lifecycle::Interrupted|Lifecycle::Aborted)|(Lifecycle::Registered,Lifecycle::Aborted)=>{
       if v.reason.is_some(){return Err(invalid())}let ids=if x.2==Lifecycle::Registered{active.entry(f).or_default()}else{running.entry(f).or_default()};let pos=ids.iter().position(|&i|i==id).ok_or_else(invalid)?;ids.remove(pos);
      },_=>return Err(invalid())
     }x.2=next;
    }
   }
  }
 }
 charge(&mut b,states.len())?;
 if states.values().any(|x|matches!(x.2,Lifecycle::Registered|Lifecycle::Executing)){return Err(invalid())}
 let end=t.last().ok_or_else(invalid)?;
 if !end.frame_ids.is_empty()||!end.cleanup_ids.is_empty()||!end.resume_ids.is_empty()||!end.lifecycle_events.is_empty(){return Err(invalid())}
 // Existing semantic replay additionally authenticates event reasons, ordering,
 // and terminal classification, including final-step events with no next snapshot.
 audit_budget(m,t,&mut b)?;
 Ok(b)
}
