//! Unified bounded diagnostic verification for the supported concrete MIR subset.
use crate::resource_accounting::{AllocationFailure, Rollback};
use crate::{Diagnostic,mir::{self,Mir},exceptional_machine::{TraceStep,PanicState},independent_exceptional as oracle,resource_accounting::{Ledger,Request},heap::Handle};
use std::collections::{HashMap,HashSet};
#[derive(Debug)]
pub enum Failure { Unsupported(Diagnostic), SemanticMismatch(Diagnostic), BudgetExceeded(Diagnostic) }
impl From<Diagnostic> for Failure {fn from(d:Diagnostic)->Self{match d.code{"MIR001"=>Self::Unsupported(d),"SRA001"=>Self::BudgetExceeded(d),_=>Self::SemanticMismatch(d)}}}
fn mismatch()->Diagnostic{Diagnostic{code:"MIR002",start:0,end:0,message:"unified semantic correspondence mismatch"}}
fn charge(b:&mut usize,n:usize)->Result<(),Diagnostic>{*b=b.checked_sub(n).ok_or(Diagnostic{code:"SRA001",start:0,end:0,message:"unified verification budget exhausted"})?;Ok(())}
#[derive(Debug)]
pub struct Report {pub terminal:PanicState,pub objects:usize,pub collections:usize,pub remaining_budget:usize,pub successful_heap_provenance:bool}
// Authenticate the ordered, independently reconstructed continuation payload vector.
fn check_payloads(a:&oracle::Step,s:&TraceStep,forward:&HashMap<usize,Handle>,b:&mut usize)->Result<(),Diagnostic>{
 charge(b,1+a.payloads.len()+s.payload_values.len())?;
 if a.payloads.len()!=s.payload_values.len(){return Err(mismatch())}
 for (&(f,r,slot,p),&observed) in a.payloads.iter().zip(&s.payload_values){
  let value=match p{oracle::Prior::Int(v)=>mir::Value::Int(v),oracle::Prior::Bool(v)=>mir::Value::Bool(v),oracle::Prior::Object(id)=>mir::Value::Managed(*forward.get(&id).ok_or_else(mismatch)?),oracle::Prior::Empty=>return Err(mismatch())};
  if observed!=(f,r,slot,value){return Err(mismatch())}
 }
 Ok(())
}
/// Handle names are opaque: only a bijection, lifetime and semantic edges matter.
/// The host must audit under the same resource budget configuration as execution.
// Normal oracle retains dead managed slots; absence of an old managed value
// is not authenticated until collection history is independently reconstructed.
fn check_transfer(a:&oracle::Step,s:&TraceStep,forward:&HashMap<usize,Handle>,b:&mut usize,exact:bool)->Result<(),Diagnostic>{
 charge(b,1)?;
 let value=|p:oracle::Prior|->Result<Option<mir::Value>,Diagnostic>{Ok(match p{oracle::Prior::Empty=>None,oracle::Prior::Int(x)=>Some(mir::Value::Int(x)),oracle::Prior::Bool(x)=>Some(mir::Value::Bool(x)),oracle::Prior::Object(id)=>Some(mir::Value::Managed(*forward.get(&id).ok_or_else(mismatch)?))})};
 match (a.return_transfer,s.return_transfer){
 (None,None)=>Ok(()),
 (Some((f,p,d,before,after)),Some((of,op,od,ob,oa)))=>{
 if (f,p,d)!=(of,op,od)||value(after)?!=Some(oa){return Err(mismatch())}
 if value(before)?!=ob && !(!exact&&matches!(before,oracle::Prior::Object(_))&&ob.is_none()){return Err(mismatch())} Ok(())},
 _=>Err(mismatch())}
}
pub fn audit(m:&Mir,t:&[TraceStep],output:&[u8],limit:usize)->Result<Report,Failure>{Ok(audit_inner(m,t,output,limit,false)?)}
fn audit_inner(m:&Mir,t:&[TraceStep],output:&[u8],limit:usize,refine:bool)->Result<Report,Diagnostic>{
 let mut budget=limit.min(20_000_000);let r=oracle::run_budget(m,&mut budget)?;oracle::compare(&r,t,output)?;
 let obligations=concrete_obligations(m,&r,&mut budget)?;
 let mut forward=HashMap::<usize,Handle>::new();let mut reverse=HashMap::<Handle,usize>::new();let mut live=HashSet::new();let mut graph=HashMap::<Handle,Vec<Handle>>::new();let mut ledger=Ledger::new(mir::accounting_layout());let mut collections=0;
 let managed=m.slots.iter().any(|ty|crate::independent_liveness::typed_state(ty).may_managed());
 for (index,s) in t.iter().take(r.steps.len()).enumerate(){
  charge(&mut budget,1+r.objects[index].len())?;
  let expected:HashMap<_,_>=r.objects[index].iter().map(|&(f,v,id)|((f,v),id)).collect();
  if s.frame_handles.len()!=s.depth{return Err(mismatch())}
  for (f,handles) in s.frame_handles.iter().enumerate(){let mut slots=HashSet::new();for &(v,h) in handles{charge(&mut budget,1)?;let id=expected.get(&(f,v)).ok_or_else(mismatch)?;if !slots.insert(v)||forward.get(id)!=Some(&h)||!live.contains(&h){return Err(mismatch())}}}
  let a=&r.steps[index];
  charge(&mut budget,a.frame_ids.len())?;
  for ids in a.cleanup_ids.iter().chain(&a.resume_ids){charge(&mut budget,1+ids.len())?;}
  if a.frame_ids!=s.frame_ids||a.cleanup_ids!=s.cleanup_ids||a.resume_ids!=s.resume_ids{return Err(mismatch())}
  check_payloads(&r.steps[index],s,&forward,&mut budget)?;check_transfer(&r.steps[index],s,&forward,&mut budget,false)?;
  let mut events=s.safepoints.iter();
  if managed&&(index+1)%256==0{let e=events.next().ok_or_else(mismatch)?;if e.pressure||!e.temporary.is_empty(){return Err(mismatch())}check_obligations(&obligations[index],&forward,e,&mut budget)?;collect(&mut ledger,&mut live,&mut graph,e,&mut budget)?;collections+=1;}
  match &r.allocations[index]{
   None=>{if !s.allocations.is_empty()||!s.resource_events.is_empty(){return Err(mismatch())}},
   Some(a)=>{
    if s.allocations.len()!=1||s.resource_events.len()!=1{return Err(mismatch())}let observed=&s.allocations[0];let bytes=s.resource_events[0];
    charge(&mut budget,1+a.edges.len())?;let edges=a.edges.iter().map(|id|forward.get(id).copied().ok_or_else(mismatch)).collect::<Result<Vec<_>,_>>()?;
    if observed.edges!=edges{return Err(Diagnostic{message:"semantic allocation edges mismatch",..mismatch()})}
    if bytes.payload_bytes<a.minimum_payload{return Err(Diagnostic{message:"semantic allocation payload below minimum",..mismatch()})}
    if bytes.edge_capacity<edges.len(){return Err(Diagnostic{message:"semantic allocation edge capacity below minimum",..mismatch()})}
    if edges.iter().any(|h|!live.contains(h)){return Err(Diagnostic{message:"semantic allocation references dead handle",..mismatch()})}
    let request=Request{payload_bytes:bytes.payload_bytes,edge_capacity:bytes.edge_capacity};
    if ledger.charge(request)?!=bytes.charge{return Err(Diagnostic{message:"semantic allocation byte charge mismatch",..mismatch()})}
    let pressure_event=events.next();ledger.check_pressure(request,observed.pressure,pressure_event.is_some())?;
    if let Some(e)=pressure_event{if !e.pressure||e.temporary!=edges{return Err(mismatch())}check_obligations(&obligations[index],&forward,e,&mut budget)?;collect(&mut ledger,&mut live,&mut graph,e,&mut budget)?;collections+=1;}
    if edges.iter().any(|h|!live.contains(h))||forward.insert(a.id,observed.handle).is_some()||reverse.insert(observed.handle,a.id).is_some(){return Err(mismatch())}
    ledger.allocate(observed.handle,request)?;live.insert(observed.handle);graph.insert(observed.handle,edges);
   }
  }
  if events.next().is_some(){return Err(mismatch())}
 }
 let end=t.last().ok_or_else(mismatch)?;if end.return_transfer.is_some()||!end.payload_values.is_empty()||!end.resource_events.is_empty()||!end.allocations.is_empty(){return Err(mismatch())}
 if !end.frame_ids.is_empty()||!end.cleanup_ids.is_empty()||!end.resume_ids.is_empty(){return Err(mismatch())}
 crate::cleanup_audit::audit_budget(m,t,&mut budget)?;
 let successful=r.terminal==PanicState::Finished;
 if successful{crate::heap_provenance::audit_budget(m,t,&mut budget)?;}else{crate::safepoint_audit::audit_budget(m,t,&mut budget)?;}
 if refine{let static_report=crate::esl::saturate_budget(m,&mut budget)?;crate::esl::check_refined_roots(m,&static_report,t,&r,&mut budget)?;}
 Ok(Report{terminal:r.terminal,objects:forward.len(),collections,remaining_budget:budget,successful_heap_provenance:successful})
}
fn collect(ledger:&mut Ledger,live:&mut HashSet<Handle>,graph:&mut HashMap<Handle,Vec<Handle>>,e:&crate::safepoint_audit::Safepoint,b:&mut usize)->Result<(),Diagnostic>{charge(b,live.len()+e.survivors.len())?;crate::safepoint_audit::verify_event(e,&e.temporary,b)?;for (h,edges) in &e.graph{charge(b,1+edges.len())?;if graph.get(h)!=Some(edges){return Err(mismatch())}}ledger.collect(&e.survivors)?;let keep:HashSet<_>=e.survivors.iter().copied().collect();live.retain(|h|keep.contains(h));graph.retain(|h,_|keep.contains(h));Ok(())}

// Backward obligations on the independently executed path, not a universal
// static fixed point. Object identities survive calls and return transfers.
fn concrete_obligations(m:&Mir,r:&oracle::Outcome,b:&mut usize)->Result<Vec<HashSet<usize>>,Diagnostic>{
 let mut future=HashSet::new();let mut result=vec![HashSet::new();r.steps.len()];
 for index in (0..r.steps.len()).rev(){let s=&r.steps[index];let block=&m.blocks[s.block];
  if let Some(a)=&r.allocations[index]{future.remove(&a.id);}
  let uses=if let Some(i)=block.instructions.get(s.instruction){mir::operands(i).0}else{match block.term.as_ref(){Some(mir::Term::ReturnValue(v)|mir::Term::Branch(v,_,_))=>vec![*v],_=>vec![]}};
  charge(b,1+uses.len()+r.objects[index].len()+future.len())?;
  for &(frame,slot,id) in &r.objects[index]{if frame+1==s.depth&&uses.contains(&slot){future.insert(id);}}
  result[index]=future.clone();
 }Ok(result)
}
// Concrete slot uses are distinct from object survival. A definition kills the
// old slot obligation even if it writes an alias of the same object.
fn slot_obligations(m:&Mir,r:&oracle::Outcome,b:&mut usize)->Result<Vec<HashSet<(usize,usize,usize)>>,Diagnostic>{
 let mut future=HashSet::new();let mut result=vec![HashSet::new();r.steps.len()];
 for index in (0..r.steps.len()).rev(){let s=&r.steps[index];let block=&m.blocks[s.block];let frame=*s.frame_ids.last().ok_or_else(mismatch)?;
  let (uses,def)=if let Some(i)=block.instructions.get(s.instruction){let (u,d)=mir::operands(i);(u,if matches!(i,mir::Inst::Invoke(..)){None}else{d})}else{(match block.term.as_ref(){Some(mir::Term::ReturnValue(v)|mir::Term::Branch(v,_,_))=>vec![*v],_=>vec![]},None)};
  charge(b,1+future.len()+r.objects[index].len().saturating_mul(uses.len()+1))?;
  let present:HashSet<_>=r.objects[index].iter().map(|&(f,v,id)|(s.frame_ids[f],v,id)).collect();
  future.retain(|x:&(usize,usize,usize)|present.contains(x)&&!(x.0==frame&&Some(x.1)==def));
  for &(f,v,id) in &r.objects[index]{if s.frame_ids[f]==frame&&uses.contains(&v){future.insert((frame,v,id));}}
  result[index]=future.clone();
 }Ok(result)
}
fn check_obligations(ids:&HashSet<usize>,map:&HashMap<usize,Handle>,e:&crate::safepoint_audit::Safepoint,b:&mut usize)->Result<(),Diagnostic>{charge(b,ids.len()+e.survivors.len())?;let survivors:HashSet<_>=e.survivors.iter().copied().collect();for id in ids{if !survivors.contains(map.get(id).ok_or_else(mismatch)?){return Err(mismatch())}}Ok(())}

/// Opt-in combined static and concrete verification under one budget. Existing USC API unchanged.
pub fn audit_typed(m:&Mir,t:&[TraceStep],output:&[u8],limit:usize)->Result<Report,Failure>{let mut report=audit(m,t,output,limit)?;let static_report=crate::esl::saturate_budget(m,&mut report.remaining_budget)?;crate::esl::check_transitions(&static_report,t,&mut report.remaining_budget)?;Ok(report)}

/// Opt-in ELR verification, preserving the existing USC and TEF APIs.
pub fn audit_roots(m:&Mir,t:&[TraceStep],output:&[u8],limit:usize)->Result<Report,Failure>{Ok(audit_inner(m,t,output,limit,true)?)}

/// TOR success-path audit: existing RIR semantics plus allocation transaction accounting.
pub fn audit_ownership(m:&Mir,t:&[TraceStep],output:&[u8],limit:usize)->Result<Report,Failure>{
 let mut r=audit_roots(m,t,output,limit)?;
 crate::resource_accounting::audit_attempts(t,mir::accounting_layout(),&mut r.remaining_budget)?;
 Ok(r)
}

/// ROC single-allocation success audit, under the existing shared budget.
pub fn audit_conservation(m:&Mir,t:&[TraceStep],output:&[u8],limit:usize)->Result<Report,Failure>{
 let mut r=audit_ownership(m,t,output,limit)?;
 crate::resource_accounting::audit_tokens(m,t,&mut r.remaining_budget)?;Ok(r)
}

/// CFR: restricted concrete prefix, allocation identity and destination preservation.
/// The failure index is a proposed cut, not an oracle prediction of exhaustion.
/// MAC independently checks logical pressure under the configured layout.
pub fn audit_concrete_failure(m:&Mir,t:&[TraceStep],output:&[u8],limit:usize)->Result<crate::resource_accounting::AttemptReport,Failure>{
 audit_failure_inner(m,t,output,&mut limit.min(20_000_000),false)
}
/// FCS strict subset: independently reconstructed payload and edge capacity,
/// concrete live-handle completeness and independently supplied layout.
pub fn audit_failure_strict(m:&Mir,t:&[TraceStep],output:&[u8],limit:usize)->Result<(crate::resource_accounting::AttemptReport,usize),Failure>{
 let mut b=limit.min(20_000_000);let report=audit_failure_inner(m,t,output,&mut b,true)?;Ok((report,b))
}
fn audit_failure_inner(m:&Mir,t:&[TraceStep],output:&[u8],b:&mut usize,strict:bool)->Result<crate::resource_accounting::AttemptReport,Failure>{
 let last=t.len().checked_sub(1).ok_or_else(mismatch)?;
 let report=crate::resource_accounting::audit_failure_budget(m,t,b)?;
 crate::resource_accounting::audit_tokens(m,t,b)?;
 crate::cleanup_audit::replay_failure_validated(m,t,b)?;
 let r=if strict {
  let maps=crate::independent_liveness::solve(m,b)?;
  oracle::run_historical_prefix(m,b,last,&mut |index,step,snapshot,_,prune,suspend_prune,b|{
   let trace=t.get(index).ok_or_else(mismatch)?;
   charge(b,1+snapshot.len()+trace.safepoints.len())?;
   if trace.block!=step.block||trace.instruction!=step.instruction||trace.frame_ids!=step.frame_ids{return Err(mismatch())}
   if !step.pending&&step.continuations.is_empty(){
    let collect=trace.safepoints.iter().any(|e|index!=last||!e.pressure);
    if collect{prune.extend(snapshot.iter().filter(|&&(f,v,_)|f+1==step.depth&&maps[step.block][step.instruction].binary_search(&v).is_err()).map(|&(_,v,_)|v));}
    if matches!(m.blocks[step.block].instructions.get(step.instruction),Some(mir::Inst::Invoke(..))){suspend_prune.extend(snapshot.iter().filter(|&&(f,v,_)|f+1==step.depth&&maps[step.block][step.instruction+1].binary_search(&v).is_err()).map(|&(_,v,_)|v));}
   }Ok(false)
  })?
 }else{oracle::run_prefix(m,b,last)?};
 if r.steps.len()!=t.len()||r.output.as_bytes()!=output{return Err(mismatch().into())}
 let mut forward=HashMap::<usize,Handle>::new();let mut reverse=HashSet::new();let mut live=HashSet::new();
 let obligations=concrete_obligations(m,&r,b)?;
 let slots=if strict{Some(slot_obligations(m,&r,b)?)}else{None};
 let managed=m.slots.iter().any(|ty|crate::independent_liveness::typed_state(ty).may_managed());
 for (index,(a,s)) in r.steps.iter().zip(t).enumerate(){
  charge(b,1+r.objects[index].len())?;
  charge(b,a.frame_ids.len())?;
  if strict {for ids in a.cleanup_ids.iter().chain(&a.resume_ids){charge(b,1+ids.len())?;}if a.cleanup_ids!=s.cleanup_ids||a.resume_ids!=s.resume_ids{return Err(mismatch().into())}}
  if (strict && a.frame_ids!=s.frame_ids)||a.block!=s.block||a.instruction!=s.instruction||a.depth!=s.depth||a.pending!=s.pending||a.active!=s.active||a.continuations!=s.continuations||s.terminal.is_some(){return Err(mismatch().into())}
  if index!=last&&(s.allocation_failure.is_some()||s.rollback.is_some()){return Err(mismatch().into())}
  let expected:HashMap<_,_>=r.objects[index].iter().map(|&(f,v,id)|((f,v),id)).collect();
  if s.frame_handles.len()!=s.depth{return Err(mismatch().into())}
  for (f,hs) in s.frame_handles.iter().enumerate(){let mut slots=HashSet::new();for &(v,h) in hs{charge(b,1)?;if !slots.insert(v)||expected.get(&(f,v)).and_then(|id|forward.get(id))!=Some(&h)||!live.contains(&h){return Err(mismatch().into())}}}
  if strict {
   for (&(f,v),id) in &expected {charge(b,1+s.frame_handles.get(f).map_or(0,Vec::len))?;if slots.as_ref().ok_or_else(mismatch)?[index].contains(&(a.frame_ids[f],v,*id)){let h=forward.get(id).ok_or_else(mismatch)?;if !s.frame_handles.get(f).ok_or_else(mismatch)?.iter().any(|&(slot,handle)|slot==v&&handle==*h){return Err(mismatch().into())}}}
  }
  if strict {
   check_payloads(a,s,&forward,b)?;check_transfer(a,s,&forward,b,false)?;
   for &(frame,_,slot,payload) in &a.payloads {
    charge(b,1+a.frame_ids.len())?;
    let level=a.frame_ids.iter().position(|&id|id==frame).ok_or_else(mismatch)?;
    if let oracle::Prior::Object(id)=payload {
     let h=*forward.get(&id).ok_or_else(mismatch)?;
     charge(b,s.frame_handles[level].len())?;
     if !live.contains(&h)||!s.frame_handles[level].contains(&(slot,h)){return Err(mismatch().into())}
     for e in &s.safepoints {charge(b,1+e.roots.len()+e.survivors.len())?;if !e.roots.contains(&h)||!e.survivors.contains(&h){return Err(mismatch().into())}}
    }
   }
  }
  if s.safepoints.first().is_some_and(|e|!e.pressure)!=(managed&&(index+1)%256==0){return Err(mismatch().into())}
  for e in &s.safepoints{check_obligations(&obligations[index],&forward,e,b)?;charge(b,live.len()+e.survivors.len())?;let keep:HashSet<_>=e.survivors.iter().copied().collect();live.retain(|h|keep.contains(h));}
  match &r.allocations[index]{None=>{if !s.allocation_attempts.is_empty(){return Err(mismatch().into())}},Some(obj)=>{
   if s.allocation_attempts.len()!=1{return Err(mismatch().into())}let attempt=&s.allocation_attempts[0];
   charge(b,1+obj.edges.len())?;let edges=obj.edges.iter().map(|id|forward.get(id).copied().ok_or_else(mismatch)).collect::<Result<Vec<_>,_>>()?;
   if attempt.edges!=edges||attempt.request.payload_bytes<obj.minimum_payload||edges.iter().any(|h|!live.contains(h)){return Err(mismatch().into())}
   if strict {
    // Reconstruct the allocation recipe from MIR and concrete operand identities.
    // The frozen runtime uses a singleton inline list and filter_map collection.
    let inst=&m.blocks[s.block].instructions[s.instruction];charge(b,1+obj.minimum_payload+obj.edges.len())?;if let mir::Inst::List(_,xs)=inst{charge(b,xs.len())?;}
    let payload=match inst {mir::Inst::Text(_,x)|mir::Inst::Wrap(_,x,_)=>x.clone().capacity(),mir::Inst::List(_,xs)=>if xs.len()==1{0}else{xs.iter().map(|_|Ok(mir::Value::Int(0))).collect::<Result<Vec<_>,crate::Diagnostic>>().map_err(|_|mismatch())?.capacity().checked_mul(std::mem::size_of::<mir::Value>()).ok_or_else(mismatch)?},_=>return Err(mismatch().into())};
    let capacity=match inst {mir::Inst::Wrap(..)=>edges.first().copied().iter().filter_map(|h|Some(*h)).collect::<Vec<_>>().capacity(),mir::Inst::List(_,xs) if xs.len()!=1=>xs.iter().filter_map(|v|expected.get(&(s.depth-1,*v)).and_then(|id|forward.get(id)).copied()).collect::<Vec<_>>().capacity(),_=>edges.first().copied().into_iter().collect::<Vec<_>>().capacity()};
    if attempt.request.payload_bytes!=payload||attempt.request.edge_capacity!=capacity{return Err(mismatch().into())}
   }
   if index==last{
    if attempt.handle.is_some()||s.allocation_failure!=Some(AllocationFailure::Capacity){return Err(mismatch().into())}
    let d=mir::operands(&m.blocks[s.block].instructions[s.instruction]).1.ok_or_else(mismatch)?;
    let before=match r.prior.ok_or_else(mismatch)?{oracle::Prior::Empty=>None,oracle::Prior::Int(x)=>Some(mir::Value::Int(x)),oracle::Prior::Bool(x)=>Some(mir::Value::Bool(x)),oracle::Prior::Object(id)=>Some(mir::Value::Managed(*forward.get(&id).ok_or_else(mismatch)?))};
    let mut after=before;
    if strict && matches!(before,Some(mir::Value::Managed(_))) && !s.pending && s.continuations.is_empty() && s.safepoints.iter().any(|e|e.pressure) {
     let maps=crate::independent_liveness::solve(m,b)?;
     if maps[s.block][s.instruction].binary_search(&d).is_err(){after=None;}
    }
    if s.rollback!=Some(Rollback{destination:d,before,after}){return Err(mismatch().into())}
   }else{let h=attempt.handle.ok_or_else(mismatch)?;if forward.insert(obj.id,h).is_some()||!reverse.insert(h){return Err(mismatch().into())}live.insert(h);}
  }}
 }
 Ok(report)
}

/// Bind verification to a host-supplied execution layout, not trace metadata.
/// Restricted to the current runtime ABI and resource scope.
pub fn audit_failure_configured(m:&Mir,t:&[TraceStep],output:&[u8],layout:crate::resource_accounting::Layout,limit:usize)->Result<(crate::resource_accounting::AttemptReport,usize),Failure>{
 if layout!=mir::accounting_layout(){return Err(mismatch().into())}
 audit_failure_strict(m,t,output,limit)
}

/// AFC restricted failure audit. In addition to strict semantic requests,
/// bind collection roots to the independently computed pruning map and the
/// authenticated frame snapshots. The cut remains proposed by the trace.
/// This is not a universal or allocator-independent exhaustion proof.
pub fn audit_failure_adversarial(m:&Mir,t:&[TraceStep],output:&[u8],layout:crate::resource_accounting::Layout,limit:usize)->Result<(crate::resource_accounting::AttemptReport,usize),Failure>{
 if layout!=mir::accounting_layout(){return Err(mismatch().into())}
 let mut b=limit.min(20_000_000);
 let report=audit_failure_inner(m,t,output,&mut b,true)?;
 let maps=crate::independent_liveness::solve(m,&mut b)?;
 for s in t {
  charge(&mut b,1+s.safepoints.len())?;
  for e in &s.safepoints {
   let mut expected=HashSet::new();
   for (f,hs) in s.frame_handles.iter().enumerate(){
    charge(&mut b,1+hs.len())?;
    for &(slot,h) in hs {
     if f+1<s.depth || s.pending || !s.continuations.is_empty() || maps[s.block][s.instruction].binary_search(&slot).is_ok(){expected.insert(h);}
    }
   }
   charge(&mut b,e.temporary.len()+e.roots.len())?;
   expected.extend(e.temporary.iter().copied());
   if expected!=e.roots.iter().copied().collect::<HashSet<_>>(){return Err(mismatch().into())}
  }
 }
 Ok((report,b))
}

/// Trace-independent first capacity failure for a deliberately restricted,
/// multi-block, single-frame subset. No production heap or trace is used.
#[derive(Debug,PartialEq,Eq)]
pub struct Prediction {pub frame_id:usize,pub depth:usize,pub sequence:usize,pub block:usize,pub instruction:usize,pub request:Request,pub cause:crate::resource_accounting::PressureCause,pub committed:usize,pub bytes:usize}
fn prediction_unsupported()->Diagnostic{Diagnostic{code:"MIR001",start:0,end:0,message:"unsupported independent prediction scope"}}
#[derive(Debug,PartialEq,Eq)]
pub struct CollectionPrediction {pub sequence:usize,pub pressure:bool,pub roots:Vec<usize>,pub survivors:Vec<usize>}
fn prediction_collect(l:&mut crate::resource_accounting::PredictionLedger,g:&mut HashMap<usize,Vec<usize>>,mut roots:Vec<usize>,b:&mut usize)->Result<(Vec<usize>,Vec<usize>),Diagnostic>{
 roots.sort_unstable();roots.dedup();let mut keep=HashSet::new();let mut work=roots.clone();
 while let Some(id)=work.pop(){charge(b,1)?;if keep.insert(id){let edges=g.get(&id).ok_or_else(mismatch)?;charge(b,edges.len())?;work.extend(edges.iter().copied());}}
 charge(b,g.len()+keep.len())?;l.collect(&keep.iter().copied().collect::<Vec<_>>())?;g.retain(|id,_|keep.contains(id));let mut survivors:Vec<_>=keep.into_iter().collect();survivors.sort_unstable();Ok((roots,survivors))
}
fn predict_inner(m:&Mir,layout:crate::resource_accounting::Layout,b:&mut usize,multi:bool,exceptional:bool,history:&mut Vec<CollectionPrediction>,outcome:&mut Option<oracle::Outcome>)->Result<Option<Prediction>,Diagnostic>{
 let predicted=replay_history(m,layout,b,multi,exceptional,history,outcome)?;
 // Existing predictors reserve None for successful completion.
 if predicted.is_none() && outcome.as_ref().ok_or_else(mismatch)?.terminal!=PanicState::Finished {
  return Err(prediction_unsupported())
 }
 Ok(predicted)
}

fn replay_history(m:&Mir,layout:crate::resource_accounting::Layout,b:&mut usize,multi:bool,exceptional:bool,history:&mut Vec<CollectionPrediction>,outcome:&mut Option<oracle::Outcome>)->Result<Option<Prediction>,Diagnostic>{
 // Reject unsupported instructions even on untaken branches; verify before indexing.
 charge(b,m.blocks.len())?;
 for block in &m.blocks {
  charge(b,block.instructions.len())?;
  if !matches!(block.term,Some(mir::Term::Return|mir::Term::Jump(_)|mir::Term::Branch(..))) && !(multi&&matches!(block.term,Some(mir::Term::ReturnValue(_)))) && !(exceptional&&matches!(block.term,Some(mir::Term::CleanupEnd))) || block.instructions.iter().any(|i|!(multi&&matches!(i,mir::Inst::Invoke(..)))&&!(exceptional&&matches!(i,mir::Inst::PushCleanup(..)|mir::Inst::RunCleanup(..)|mir::Inst::RunCleanupExit(..)|mir::Inst::Panic(..)|mir::Inst::Assert(..)))&&!matches!(i,mir::Inst::Text(..)|mir::Inst::List(..)|mir::Inst::Wrap(..)|mir::Inst::Const(_,mir::Value::Int(_)|mir::Value::Bool(_))|mir::Inst::Copy(..)|mir::Inst::Print(..)|mir::Inst::Index(..)|mir::Inst::IsOk(..)|mir::Inst::IsSome(..)|mir::Inst::ResultValue(..)|mir::Inst::Unwrap(..)|mir::Inst::Binary(..)|mir::Inst::BinaryAt(..))){return Err(prediction_unsupported())}
 }
 let maps=crate::independent_liveness::solve(m,b)?;

 let managed=m.slots.iter().any(|ty|crate::independent_liveness::typed_state(ty).may_managed());
 let mut ledger=crate::resource_accounting::PredictionLedger::new(layout);let mut graph=HashMap::new();let mut committed=0;let mut prediction=None;
 let result=oracle::run_predict(m,b,&mut |sequence,step,snapshot,frame_ids,prune,suspend_prune,b|{
  charge(b,1+snapshot.len())?;
  if sequence>=100_000||(!multi&&step.depth!=1)||(!exceptional&&(step.pending||!step.continuations.is_empty())){return Err(prediction_unsupported())}
  let conservative=step.pending||!step.continuations.is_empty();
  let slots:HashMap<_,_>=snapshot.iter().filter(|&&(f,_,_)|f+1==step.depth).map(|&(_,slot,id)|(slot,id)).collect();
  charge(b,step.payloads.len())?;
  let roots=||snapshot.iter().filter(|&&(f,slot,_)|f+1<step.depth||conservative||maps[step.block][step.instruction].binary_search(&slot).is_ok()).map(|&(_,_,id)|id).chain(step.payloads.iter().filter_map(|&(_,_,_,p)|match p{oracle::Prior::Object(id)=>Some(id),_=>None})).collect::<Vec<_>>();
  let dead=||snapshot.iter().filter(|&&(f,slot,_)|f+1==step.depth&&!conservative&&maps[step.block][step.instruction].binary_search(&slot).is_err()).map(|&(_,slot,_)|slot);
  if managed&&(sequence+1)%256==0{charge(b,snapshot.len())?;let (roots,survivors)=prediction_collect(&mut ledger,&mut graph,roots(),b)?;history.push(CollectionPrediction{sequence,pressure:false,roots,survivors});prune.extend(dead());}
  let Some(inst)=m.blocks[step.block].instructions.get(step.instruction) else{return Ok(false)};
  if matches!(inst,mir::Inst::Invoke(..)){if step.depth>=64{return Err(prediction_unsupported())}charge(b,snapshot.len())?;suspend_prune.extend(snapshot.iter().filter(|&&(f,slot,_)|f+1==step.depth&&!conservative&&maps[step.block][step.instruction+1].binary_search(&slot).is_err()).map(|&(_,slot,_)|slot));return Ok(false)}
  let (uses,_)=mir::operands(inst);charge(b,uses.len())?;
  let edges:Vec<usize>=uses.iter().filter_map(|v|slots.get(v).copied()).collect();
  let request=match inst{
   mir::Inst::Text(_,x)=>{charge(b,x.len())?;Request{payload_bytes:x.clone().capacity(),edge_capacity:0}},
   mir::Inst::Wrap(_,x,_)=>{charge(b,x.len())?;Request{payload_bytes:x.clone().capacity(),edge_capacity:edges.first().map(|_|std::mem::MaybeUninit::<Handle>::uninit()).iter().filter_map(|h|Some(*h)).collect::<Vec<_>>().capacity()}},
   mir::Inst::List(_,xs)=>{let payload=if xs.len()==1{0}else{xs.iter().map(|_|Ok(mir::Value::Int(0))).collect::<Result<Vec<_>,Diagnostic>>()?.capacity().checked_mul(std::mem::size_of::<mir::Value>()).ok_or_else(mismatch)?};let capacity=if xs.len()==1{edges.first().map(|_|std::mem::MaybeUninit::<Handle>::uninit()).into_iter().collect::<Vec<_>>().capacity()}else{xs.iter().filter_map(|v|slots.get(v).map(|_|std::mem::MaybeUninit::<Handle>::uninit())).collect::<Vec<_>>().capacity()};Request{payload_bytes:payload,edge_capacity:capacity}},
   _=>return Ok(false)
  };
  if edges.iter().any(|id|!graph.contains_key(id)){return Err(mismatch())}
  if ledger.pressure(request)?{charge(b,snapshot.len()+edges.len())?;let mut r=roots();r.extend(edges.iter().copied());let (roots,survivors)=prediction_collect(&mut ledger,&mut graph,r,b)?;history.push(CollectionPrediction{sequence,pressure:true,roots,survivors});prune.extend(dead());}
  if let Some(cause)=ledger.pressure_cause(request)?{prediction=Some(Prediction{frame_id:*frame_ids.last().ok_or_else(mismatch)?,depth:step.depth,sequence,block:step.block,instruction:step.instruction,request,cause,committed,bytes:ledger.bytes()});return Ok(true)}
  ledger.allocate(committed,request)?;graph.insert(committed,edges);committed+=1;Ok(false)
 })?;
 *outcome=Some(result);Ok(prediction)
}
/// None means successful completion in the supported scope, not an unknown result.
pub fn predict_first_failure(m:&Mir,layout:crate::resource_accounting::Layout,limit:usize)->Result<(Option<Prediction>,usize),Failure>{
 if layout.object_bytes!=mir::accounting_layout().object_bytes||layout.handle_bytes!=mir::accounting_layout().handle_bytes{return Err(prediction_unsupported().into())}
 let mut b=limit.min(20_000_000);let p=predict_inner(m,layout,&mut b,false,false,&mut Vec::new(),&mut None)?;Ok((p,b))
}
/// Compare independently predicted first failure to the existing AFC audit.
pub fn audit_failure_predicted(m:&Mir,t:&[TraceStep],output:&[u8],layout:crate::resource_accounting::Layout,limit:usize)->Result<(crate::resource_accounting::AttemptReport,usize),Failure>{
 let (p,b)=predict_first_failure(m,layout,limit)?;let p=p.ok_or_else(mismatch)?;
 let last=t.last().ok_or_else(mismatch)?;if p.sequence!=t.len()-1||p.block!=last.block||p.instruction!=last.instruction||last.allocation_attempts.first().map(|a|a.request)!=Some(p.request){return Err(mismatch().into())}
 let (r,b)=audit_failure_adversarial(m,t,output,layout,b)?;
 if r.cause!=Some(p.cause)||r.committed!=p.committed||r.bytes!=p.bytes{return Err(mismatch().into())}Ok((r,b))
}

/// Multi-frame normal-control prediction. Exceptional cleanup remains unsupported.
pub fn predict_multiframe_failure(m:&Mir,layout:crate::resource_accounting::Layout,limit:usize)->Result<(Option<Prediction>,usize),Failure>{
 if layout.object_bytes!=mir::accounting_layout().object_bytes||layout.handle_bytes!=mir::accounting_layout().handle_bytes{return Err(prediction_unsupported().into())}
 let mut b=limit.min(20_000_000);let p=predict_inner(m,layout,&mut b,true,false,&mut Vec::new(),&mut None)?;Ok((p,b))
}
pub fn audit_multiframe_failure(m:&Mir,t:&[TraceStep],output:&[u8],layout:crate::resource_accounting::Layout,limit:usize)->Result<(crate::resource_accounting::AttemptReport,usize),Failure>{
 let (p,b)=predict_multiframe_failure(m,layout,limit)?;let p=p.ok_or_else(mismatch)?;
 let last=t.last().ok_or_else(mismatch)?;
 if p.sequence!=t.len()-1||p.block!=last.block||p.instruction!=last.instruction||p.depth!=last.depth||last.frame_ids.last()!=Some(&p.frame_id)||last.allocation_attempts.first().map(|a|a.request)!=Some(p.request){return Err(mismatch().into())}
 let (r,b)=audit_failure_adversarial(m,t,output,layout,b)?;
 if r.cause!=Some(p.cause)||r.committed!=p.committed||r.bytes!=p.bytes{return Err(mismatch().into())}Ok((r,b))
}

/// Exceptional capacity prediction; non-capacity terminal outcomes fail closed.
pub fn predict_exceptional_failure(m:&Mir,layout:crate::resource_accounting::Layout,limit:usize)->Result<(Option<Prediction>,usize),Failure>{
 if layout.object_bytes!=mir::accounting_layout().object_bytes||layout.handle_bytes!=mir::accounting_layout().handle_bytes{return Err(prediction_unsupported().into())}
 let mut b=limit.min(20_000_000);let p=predict_inner(m,layout,&mut b,true,true,&mut Vec::new(),&mut None)?;Ok((p,b))
}
pub fn audit_exceptional_failure(m:&Mir,t:&[TraceStep],output:&[u8],layout:crate::resource_accounting::Layout,limit:usize)->Result<(crate::resource_accounting::AttemptReport,usize),Failure>{
 let (p,b)=predict_exceptional_failure(m,layout,limit)?;let p=p.ok_or_else(mismatch)?;
 let last=t.last().ok_or_else(mismatch)?;
 if p.sequence!=t.len()-1||p.block!=last.block||p.instruction!=last.instruction||p.depth!=last.depth||last.frame_ids.last()!=Some(&p.frame_id)||last.allocation_attempts.first().map(|a|a.request)!=Some(p.request){return Err(mismatch().into())}
 let (r,b)=audit_failure_adversarial(m,t,output,layout,b)?;
 if r.cause!=Some(p.cause)||r.committed!=p.committed||r.bytes!=p.bytes{return Err(mismatch().into())}Ok((r,b))
}

/// ICH: predict collection events without trace input, within the existing predictor scope.
pub fn predict_collection_history(m:&Mir,layout:crate::resource_accounting::Layout,limit:usize)->Result<(Option<Prediction>,Vec<CollectionPrediction>,usize),Failure>{
 if layout.object_bytes!=mir::accounting_layout().object_bytes||layout.handle_bytes!=mir::accounting_layout().handle_bytes{return Err(prediction_unsupported().into())}
 let mut b=limit.min(20_000_000);let mut history=Vec::new();let p=predict_inner(m,layout,&mut b,true,true,&mut history,&mut None)?;Ok((p,history,b))
}
/// Compare independently predicted event order and semantic root/survivor sets.
/// Handle identity is bound by the existing integrated failure audit.
pub fn audit_collection_failure(m:&Mir,t:&[TraceStep],output:&[u8],layout:crate::resource_accounting::Layout,limit:usize)->Result<(crate::resource_accounting::AttemptReport,usize),Failure>{
 let (p,history,mut b)=predict_collection_history(m,layout,limit)?;let p=p.ok_or_else(mismatch)?;
 if p.sequence.checked_add(1)!=Some(t.len()){return Err(mismatch().into())}
 let mut handles=Vec::new();let mut events=history.iter();
 for (sequence,s) in t.iter().enumerate(){
  charge(&mut b,1+s.safepoints.len()+s.allocation_attempts.len())?;
  for e in &s.safepoints{
   let h=events.next().ok_or_else(mismatch)?;
   if h.sequence!=sequence||h.pressure!=e.pressure{return Err(mismatch().into())}
   charge(&mut b,1+h.roots.len()+h.survivors.len()+e.roots.len()+e.survivors.len())?;
   let map=|ids:&[usize]|->Result<HashSet<Handle>,Diagnostic>{ids.iter().map(|&id|handles.get(id).copied().ok_or_else(mismatch)).collect()};
   if map(&h.roots)?!=e.roots.iter().copied().collect()||map(&h.survivors)?!=e.survivors.iter().copied().collect(){return Err(mismatch().into())}
  }
  for a in &s.allocation_attempts{if let Some(h)=a.handle{handles.push(h);}}
 }
 if events.next().is_some(){return Err(mismatch().into())}
 audit_exceptional_failure(m,t,output,layout,b)
}

/// HDA: exact destination authentication for supported successful executions.
/// Legacy APIs retain their diagnostic compatibility; this API fails closed.
pub fn audit_historical_success(m:&Mir,t:&[TraceStep],output:&[u8],layout:crate::resource_accounting::Layout,limit:usize)->Result<Report,Failure>{
 audit_exact_history(m,t,output,layout,limit,false)
}

// The independent replay determines both pruning and terminal state. Never
// infer a missing prior from the trace, even when another alias survives.
fn audit_exact_history(m:&Mir,t:&[TraceStep],output:&[u8],layout:crate::resource_accounting::Layout,
                       limit:usize,allow_fault:bool)->Result<Report,Failure>{
 if layout!=mir::accounting_layout(){return Err(prediction_unsupported().into())}
 let mut b=limit.min(20_000_000);let mut history=Vec::new();let mut outcome=None;
 if replay_history(m,layout,&mut b,true,true,&mut history,&mut outcome)?.is_some(){return Err(mismatch().into())}
 if !allow_fault && outcome.as_ref().ok_or_else(mismatch)?.terminal!=PanicState::Finished {
  return Err(prediction_unsupported().into())
 }
 let r=outcome.ok_or_else(mismatch)?;oracle::compare(&r,t,output)?;
 let mut forward=HashMap::<usize,Handle>::new();let mut reverse=HashSet::new();let mut events=history.iter();
 for (sequence,(a,s)) in r.steps.iter().zip(t).enumerate(){
  charge(&mut b,1+s.safepoints.len()+s.allocations.len())?;
  for e in &s.safepoints{
   let h=events.next().ok_or_else(mismatch)?;
   if h.sequence!=sequence||h.pressure!=e.pressure{return Err(mismatch().into())}
   charge(&mut b,1+h.roots.len()+h.survivors.len()+e.roots.len()+e.survivors.len())?;
   let map=|ids:&[usize]|->Result<HashSet<Handle>,Diagnostic>{ids.iter().map(|id|forward.get(id).copied().ok_or_else(mismatch)).collect()};
   let roots:HashSet<_>=e.roots.iter().copied().collect();let survivors:HashSet<_>=e.survivors.iter().copied().collect();
   if map(&h.roots)?!=roots||map(&h.survivors)?!=survivors||survivors.len()!=e.survivors.len(){return Err(mismatch().into())}
  }
  check_transfer(a,s,&forward,&mut b,true)?;
  match (&r.allocations[sequence],s.allocations.as_slice()){
   (None,[])=>{},(Some(a),[o])=>{if forward.insert(a.id,o.handle).is_some()||!reverse.insert(o.handle){return Err(mismatch().into())}},_=>return Err(mismatch().into())
  }
 }
 if events.next().is_some()||!t.last().ok_or_else(mismatch)?.safepoints.is_empty(){return Err(mismatch().into())}
 audit(m,t,output,b)
}

/// Diagnostic audit for an explicitly selected conservative (no-pruning) execution.
/// Successful bounded oracle scope only; the caller must establish the root-map mode.
/// Allocation byte requests are observed, not independently reconstructed here.
pub fn rrf_fallback_check(m:&Mir,t:&[TraceStep],output:&[u8],limit:usize)->Result<usize,Failure>{
 let (left,_)=fallback_accounting(m,t,output,limit,false)?;Ok(left)
}
/// PAC opt-in host recipe authentication plus portable cumulative units.
/// Explicit fallback scope; does not authenticate runtime mode or failure prefixes.
pub fn pac_fallback_check(m:&Mir,t:&[TraceStep],output:&[u8],layout:crate::resource_accounting::Layout,limit:usize)->Result<(usize,u64),Failure>{
 if layout!=mir::accounting_layout(){return Err(prediction_unsupported().into())}
 fallback_accounting(m,t,output,limit,true)
}
fn fallback_accounting(m:&Mir,t:&[TraceStep],output:&[u8],limit:usize,pac:bool)->Result<(usize,u64),Failure>{
 let mut units=0u64;let mut b=limit.min(20_000_000);let r=oracle::run_budget(m,&mut b)?;
 if r.terminal!=PanicState::Finished{return Err(prediction_unsupported().into())}
 oracle::compare(&r,t,output)?;
 let mut forward=HashMap::<usize,Handle>::new();let mut reverse=HashSet::new();let mut live=HashSet::new();let mut graph=HashMap::new();let mut ledger=Ledger::new(mir::accounting_layout());
 for (index,(a,s)) in r.steps.iter().zip(t).enumerate(){
  charge(&mut b,1+r.objects[index].len()+s.depth+s.safepoints.len())?;
  if a.frame_ids!=s.frame_ids||a.cleanup_ids!=s.cleanup_ids||a.resume_ids!=s.resume_ids||s.frame_handles.len()!=s.depth||s.resource_failure.is_some(){return Err(mismatch().into())}
  let mut expected=vec![Vec::new();s.depth];
  for &(f,v,id) in &r.objects[index]{let h=*forward.get(&id).ok_or_else(mismatch)?;if !live.contains(&h){return Err(mismatch().into())}expected[f].push((v,h));}
  for (x,y) in expected.iter_mut().zip(&s.frame_handles){charge(&mut b,x.len()+y.len())?;x.sort_by_key(|p|p.0);if x.as_slice()!=y.as_slice(){return Err(mismatch().into())}}
  check_payloads(a,s,&forward,&mut b)?;check_transfer(a,s,&forward,&mut b,true)?;
  match &r.allocations[index]{
   None=>{if !s.safepoints.is_empty()||!s.allocations.is_empty()||!s.resource_events.is_empty(){return Err(mismatch().into())}},
   Some(o)=>{
    if s.allocations.len()!=1||s.resource_events.len()!=1||s.safepoints.len()>1{return Err(mismatch().into())}
    let obs=&s.allocations[0];let bytes=s.resource_events[0];charge(&mut b,1+o.edges.len())?;
    let edges=o.edges.iter().map(|id|forward.get(id).copied().ok_or_else(mismatch)).collect::<Result<Vec<_>,_>>()?;
    let request=Request{payload_bytes:bytes.payload_bytes,edge_capacity:bytes.edge_capacity};
    if pac {
     let inst=m.blocks[a.block].instructions.get(a.instruction).ok_or_else(mismatch)?;
     let (payload,capacity,logical)=match inst{
      mir::Inst::Text(_,x)=>{charge(&mut b,x.len())?;(x.clone().capacity(),0,x.len())},
      mir::Inst::Wrap(_,x,_)=>{charge(&mut b,x.len())?;(x.clone().capacity(),edges.first().copied().iter().filter_map(|h|Some(*h)).collect::<Vec<_>>().capacity(),x.len())},
      mir::Inst::List(_,xs)=>{charge(&mut b,xs.len().saturating_mul(expected.last().map_or(1,|f|f.len().max(1))))?;
       let payload=if xs.len()==1{0}else{xs.iter().map(|_|Ok(mir::Value::Int(0))).collect::<Result<Vec<_>,Diagnostic>>()?.capacity().checked_mul(std::mem::size_of::<mir::Value>()).ok_or_else(mismatch)?};
       let cap=if xs.len()==1{edges.first().copied().into_iter().collect::<Vec<_>>().capacity()}else{xs.iter().filter_map(|v|expected.last().and_then(|f|f.iter().find(|p|p.0==*v)).map(|p|p.1)).collect::<Vec<_>>().capacity()};
       (payload,cap,xs.len())},
      _=>return Err(prediction_unsupported().into())};
     let exact=Request{payload_bytes:payload,edge_capacity:capacity};
     if request!=exact||s.allocation_attempts.len()!=1||s.allocation_attempts[0].request!=exact{return Err(mismatch().into())}
     units=units.checked_add(crate::resource_accounting::pac_units(u64::try_from(logical).map_err(|_|mismatch())?,u64::try_from(edges.len()).map_err(|_|mismatch())?)?).ok_or_else(mismatch)?;
    }
    if obs.edges!=edges||bytes.payload_bytes<o.minimum_payload||bytes.edge_capacity<edges.len()||ledger.charge(request)?!=bytes.charge{return Err(mismatch().into())}
    ledger.check_pressure(request,obs.pressure,!s.safepoints.is_empty())?;
    if let Some(e)=s.safepoints.first(){
     let mut required:Vec<_>=expected.iter().flatten().map(|p|p.1).collect();required.extend(edges.iter().copied());
     charge(&mut b,required.len()+e.roots.len()+e.survivors.len())?;
     if !e.pressure||e.temporary!=edges||required.iter().copied().collect::<HashSet<_>>()!=e.roots.iter().copied().collect()||e.survivors.iter().copied().collect::<HashSet<_>>().len()!=e.survivors.len(){return Err(mismatch().into())}
     crate::safepoint_audit::verify_event(e,&required,&mut b)?;
     collect(&mut ledger,&mut live,&mut graph,e,&mut b)?;
    }
    if edges.iter().any(|h|!live.contains(h))||forward.insert(o.id,obs.handle).is_some()||!reverse.insert(obs.handle){return Err(mismatch().into())}
    ledger.allocate(obs.handle,request)?;live.insert(obs.handle);graph.insert(obs.handle,edges);
   }
  }
 }
 let end=t.last().ok_or_else(mismatch)?;if !end.safepoints.is_empty()||!end.allocations.is_empty()||!end.resource_events.is_empty()||!end.frame_handles.is_empty()||!end.frame_ids.is_empty()||!end.cleanup_ids.is_empty()||!end.resume_ids.is_empty()||!end.payload_values.is_empty()||end.return_transfer.is_some(){return Err(mismatch().into())}
 crate::cleanup_audit::audit_budget(m,t,&mut b)?;
 if pac{crate::resource_accounting::audit_attempts(t,mir::accounting_layout(),&mut b)?;}
 Ok((b,units))
}

/// FRC: authenticate eligibility for the natural managed root-map fallback.
/// The production map computation has its own fixed analysis budget; it is
/// not an independent proof of the mode or charged to the audit fuel.
/// Successful executions only; observed allocation sizes retain RRF scope.
pub fn frc_fallback_check(m:&Mir,t:&[TraceStep],output:&[u8],limit:usize)->Result<usize,Failure>{
 let mut b=limit.min(20_000_000);
 mir::verify_with_budget(m,&mut b)?;
 charge(&mut b,m.slots.len())?;
 if !m.slots.iter().any(|ty|!matches!(ty,crate::semantic::Type::Int|crate::semantic::Type::Bool|crate::semantic::Type::Decimal|crate::semantic::Type::Unit))||mir::root_maps(m).is_some(){return Err(prediction_unsupported().into())}
 rrf_fallback_check(m,t,output,b)
}

/// Diagnostic portable conservation at the last observed heap state.
#[derive(Debug,PartialEq,Eq)]
pub struct PortableConservation {pub committed:u64,pub live:u64,pub reclaimed:u64,pub rejected:Option<crate::resource_accounting::PressureCause>,pub remaining_budget:usize}
pub fn prc_check(m:&Mir,t:&[TraceStep],output:&[u8],layout:crate::resource_accounting::Layout,limit:usize)->Result<PortableConservation,Failure>{
 if layout!=mir::accounting_layout(){return Err(prediction_unsupported().into())}
 let mut b=limit.min(20_000_000);let mut history=Vec::new();let mut outcome=None;
 let prediction=predict_inner(m,layout,&mut b,true,true,&mut history,&mut outcome)?;
 if prediction.is_some(){
  let (_,left)=audit_collection_failure(m,t,output,layout,b)?;
  b=left;
 }else{
  b=audit_historical_success(m,t,output,layout,b)?.remaining_budget;
  // Portable conservation alone cannot authenticate the host byte ledger.
  // Check successful retries with the same attempt and ownership records.
  crate::resource_accounting::audit_attempts(t,layout,&mut b)?;
  crate::resource_accounting::audit_tokens(m,t,&mut b)?;
  charge(&mut b,t.len())?;
  if t.iter().any(|s|s.rollback.is_some()||s.allocation_failure.is_some()||s.resource_failure.is_some()){
   return Err(mismatch().into())
  }
 }
 let r=outcome.ok_or_else(mismatch)?;
 let mut live=HashMap::<usize,u64>::new();let mut committed=0u64;let mut reclaimed=0u64;let mut events=history.iter().peekable();
 for (i,a) in r.steps.iter().enumerate(){
  charge(&mut b,1)?;
  while events.peek().is_some_and(|e|e.sequence==i){
   let e=events.next().ok_or_else(mismatch)?;charge(&mut b,live.len()+e.survivors.len())?;
   let keep:HashSet<_>=e.survivors.iter().copied().collect();if keep.len()!=e.survivors.len()||keep.iter().any(|id|!live.contains_key(id)){return Err(mismatch().into())}
   let removed=live.iter().filter(|(id,_)|!keep.contains(*id)).try_fold(0u64,|n,(_,v)|n.checked_add(*v)).ok_or_else(mismatch)?;
   reclaimed=reclaimed.checked_add(removed).ok_or_else(mismatch)?;live.retain(|id,_|keep.contains(id));
  }
  if let Some(o)=&r.allocations[i]{
   let inst=m.blocks[a.block].instructions.get(a.instruction).ok_or_else(mismatch)?;
   let payload=match inst{mir::Inst::Text(_,x)|mir::Inst::Wrap(_,x,_)=>x.len(),mir::Inst::List(_,xs)=>xs.len(),_=>return Err(prediction_unsupported().into())};
   charge(&mut b,1+payload+o.edges.len())?;
   if o.edges.iter().any(|id|!live.contains_key(id)){return Err(mismatch().into())}
   let cost=crate::resource_accounting::pac_units(u64::try_from(payload).map_err(|_|mismatch())?,u64::try_from(o.edges.len()).map_err(|_|mismatch())?)?;
   if live.insert(o.id,cost).is_some(){return Err(mismatch().into())}committed=committed.checked_add(cost).ok_or_else(mismatch)?;
  }
 }
 charge(&mut b,live.len())?;
 let total=live.values().try_fold(0u64,|n,v|n.checked_add(*v)).ok_or_else(mismatch)?;
 if events.next().is_some()||total.checked_add(reclaimed)!=Some(committed){return Err(mismatch().into())}
 Ok(PortableConservation{committed,live:total,reclaimed,rejected:prediction.map(|p|p.cause),remaining_budget:b})
}

/// TAC: exact transfer authentication on successful precise executions.
/// Before a panic, permit completed transfers into independently empty slots.
/// Collections, in-flight unwind transfers and overwrites remain outside this
/// slice. In particular an old managed value may have been pruned.
/// Capacity failures remain outside this API.
pub fn tac_check(m:&Mir,t:&[TraceStep],output:&[u8],limit:usize)->Result<usize,Failure>{
 let mut b=limit.min(20_000_000);
 let r=oracle::run_budget(m,&mut b)?;
 charge(&mut b,t.len())?;oracle::compare(&r,t,output)?;
 let end=t.last().ok_or_else(mismatch)?;
 if end.return_transfer.is_some()||!end.payload_values.is_empty(){return Err(mismatch().into())}
 if r.terminal==PanicState::Finished{
  b=audit_historical_success(m,t,output,mir::accounting_layout(),b)?.remaining_budget;
 }else{
  for s in t {
   charge(&mut b,1+s.safepoints.len())?;
   if !s.safepoints.is_empty() || s.resource_failure.is_some() {
    return Err(prediction_unsupported().into());
   }
  }
  // compare established the step alignment and the extra terminal row.
  // Classify eligibility from the oracle, never from a claimed empty slot.
  for (expected, observed) in r.steps.iter().zip(t) {
   charge(&mut b,1)?;
   match (expected.return_transfer, observed.return_transfer) {
    (None,None) => {}
    (Some((_,_,_,prior,_)),Some(_)) => {
     if expected.pending || !matches!(prior,oracle::Prior::Empty) {
      return Err(prediction_unsupported().into());
     }
    }
    _ => return Err(mismatch().into()),
   }
  }
  // audit authenticates source, caller, destination, prior and returned value
  // against the allocation bijection. Its managed-prior exception cannot apply.
  b=audit(m,t,output,b)?.remaining_budget;
 }
 b=crate::cleanup_audit::dlc_check(m,t,output,b)?;
 Ok(b)
}

/// Exact-history TAC for completed writes, including a later panic or double fault.
/// The legacy tac_check retains its restricted exceptional contract.
pub fn tac_check_history(m:&Mir,t:&[TraceStep],output:&[u8],limit:usize)->Result<usize,Failure>{
 let mut b=limit.min(20_000_000);
 for step in t {
  charge(&mut b,1)?;
  if step.resource_failure.is_some() || step.allocation_failure.is_some() ||
     step.rollback.is_some() || (step.pending && step.return_transfer.is_some()) {
   return Err(prediction_unsupported().into())
  }
 }
 let report=audit_exact_history(m,t,output,mir::accounting_layout(),b,true)?;
 Ok(crate::cleanup_audit::dlc_check(m,t,output,report.remaining_budget)?)
}
