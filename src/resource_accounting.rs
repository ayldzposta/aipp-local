//! Independent arithmetic ledger for explicit allocation charges. The caller
//! supplies the ABI/layout contract; this is not an independent payload-size oracle.
use crate::{Diagnostic,heap::Handle};
use std::collections::{HashMap,HashSet};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Layout {pub object_bytes:usize,pub handle_bytes:usize,pub byte_limit:usize,pub object_limit:usize}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Request {pub payload_bytes:usize,pub edge_capacity:usize}
fn invalid()->Diagnostic{Diagnostic{code:"MIR002",start:0,end:0,message:"resource accounting mismatch"}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PressureCause { ObjectLimit, ByteLimit, Both }
pub struct LedgerCore<K> {layout:Layout,live:HashMap<K,usize>,issued:HashSet<K>,bytes:usize}
pub type Ledger=LedgerCore<Handle>;
pub(crate) type PredictionLedger=LedgerCore<usize>;
impl<K: Copy + Eq + std::hash::Hash> LedgerCore<K> {
 pub fn new(layout:Layout)->Self{Self{layout,live:HashMap::new(),issued:HashSet::new(),bytes:0}}
 pub fn bytes(&self)->usize{self.bytes}
 pub fn charge(&self,r:Request)->Result<usize,Diagnostic>{r.edge_capacity.checked_mul(self.layout.handle_bytes).and_then(|n|n.checked_add(self.layout.object_bytes)).and_then(|n|n.checked_add(r.payload_bytes)).ok_or_else(invalid)}
 pub fn pressure_cause(&self,r:Request)->Result<Option<PressureCause>,Diagnostic>{let n=self.charge(r)?;let objects=self.live.len()>=self.layout.object_limit;let bytes=self.bytes.checked_add(n).map_or(true,|x|x>self.layout.byte_limit);Ok(match (objects,bytes){(true,true)=>Some(PressureCause::Both),(true,false)=>Some(PressureCause::ObjectLimit),(false,true)=>Some(PressureCause::ByteLimit),_=>None})}
 pub fn pressure(&self,r:Request)->Result<bool,Diagnostic>{let n=self.charge(r)?;Ok(self.live.len()>=self.layout.object_limit||self.bytes.checked_add(n).map_or(true,|x|x>self.layout.byte_limit))}
 pub fn check_pressure(&self,r:Request,flag:bool,event:bool)->Result<(),Diagnostic>{if self.pressure(r)?!=flag||flag!=event{return Err(invalid())}Ok(())}
 pub fn allocate(&mut self,h:K,r:Request)->Result<(),Diagnostic>{if self.issued.contains(&h)||self.pressure(r)?{return Err(invalid())}let n=self.charge(r)?;self.bytes=self.bytes.checked_add(n).ok_or_else(invalid)?;self.issued.insert(h);self.live.insert(h,n);Ok(())}
 pub fn collect(&mut self,survivors:&[K])->Result<(),Diagnostic>{let keep:HashSet<_>=survivors.iter().copied().collect();if keep.len()!=survivors.len()||keep.iter().any(|h|!self.live.contains_key(h)){return Err(invalid())}self.live.retain(|h,_|keep.contains(h));self.bytes=self.live.values().try_fold(0usize,|n,v|n.checked_add(*v)).ok_or_else(invalid)?;Ok(())}
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Observation {pub payload_bytes:usize,pub edge_capacity:usize,pub charge:usize}

/// Observed allocation transaction, including failed attempts. No physical
/// reservation is implied: bytes are the frozen heap's logical charge.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Attempt {pub request:Request,pub edges:Vec<Handle>,pub pressure:bool,pub before:usize,pub after_collection:Option<usize>,pub after:Option<usize>,pub handle:Option<Handle>}
#[derive(Debug,PartialEq,Eq)]
pub struct AttemptReport {pub committed:usize,pub rejected:usize,pub bytes:usize,pub cause:Option<PressureCause>}
fn spend(b:&mut usize,n:usize)->Result<(),Diagnostic>{*b=b.checked_sub(n).ok_or(Diagnostic{code:"SRA001",start:0,end:0,message:"allocation audit budget exhausted"})?;Ok(())}
/// Resource-only prefix audit. Does not establish control-flow or semantic
/// completeness on failure paths. Rejects incomplete collection observations.
pub fn audit_attempts(t:&[crate::exceptional_machine::TraceStep],layout:Layout,b:&mut usize)->Result<AttemptReport,Diagnostic>{
 if t.is_empty(){return Err(invalid())}let mut l=Ledger::new(layout);let mut graph=crate::heap_provenance::Heap::default();let mut committed=0;let mut rejected=0;let mut cause=None;
 for (index,s) in t.iter().enumerate(){
  spend(b,1)?;if s.sequence!=index{return Err(invalid())}
  if s.terminal.is_some(){if index+1!=t.len()||!s.allocation_attempts.is_empty()||!s.allocations.is_empty()||!s.resource_events.is_empty()||!s.safepoints.is_empty()||s.resource_failure.is_some(){return Err(invalid())}continue}
  if s.resource_failure.is_some()&&index+1!=t.len(){return Err(invalid())}
  if index+1==t.len()&&s.resource_failure.is_none(){return Err(invalid())}
  let mut events=s.safepoints.iter().peekable();let mut allocations=s.allocations.iter();let mut resources=s.resource_events.iter();
  if events.peek().is_some_and(|e|!e.pressure){let e=events.next().unwrap();if !e.temporary.is_empty(){return Err(invalid())}spend(b,l.live.len())?;graph.collect(e,&[],b)?;l.collect(&e.survivors)?;}
  for (ordinal,a) in s.allocation_attempts.iter().enumerate(){
   spend(b,1+a.edges.len())?;if a.before!=l.bytes()||a.request.edge_capacity<a.edges.len()||a.edges.iter().any(|h|!l.live.contains_key(h))||a.pressure!=l.pressure(a.request)?{return Err(invalid())}
   if a.pressure{let e=events.next().ok_or_else(invalid)?;if !e.pressure||e.temporary!=a.edges{return Err(invalid())}spend(b,l.live.len())?;graph.collect(e,&a.edges,b)?;l.collect(&e.survivors)?;}
   if a.after_collection!=Some(l.bytes())||a.edges.iter().any(|h|!l.live.contains_key(h)){return Err(invalid())}
   if let Some(h)=a.handle{let observed=allocations.next().ok_or_else(invalid)?;let r=resources.next().ok_or_else(invalid)?;if observed.handle!=h||observed.edges!=a.edges||observed.pressure!=a.pressure||r.payload_bytes!=a.request.payload_bytes||r.edge_capacity!=a.request.edge_capacity||r.charge!=l.charge(a.request)?{return Err(invalid())}graph.allocate(observed,b)?;l.allocate(h,a.request)?;committed+=1;}
   else{if s.resource_failure!=Some("RUN004")||ordinal+1!=s.allocation_attempts.len()||!l.pressure(a.request)?{return Err(invalid())}cause=l.pressure_cause(a.request)?;rejected+=1;}
   if a.after!=Some(l.bytes()){return Err(invalid())}
  }
  if s.resource_failure==Some("RUN004")&&rejected!=1{return Err(invalid())}
  if events.next().is_some()||allocations.next().is_some()||resources.next().is_some(){return Err(invalid())}
 }
 Ok(AttemptReport{committed,rejected,bytes:l.bytes(),cause})
}

pub fn audit_runtime_attempts(t:&[crate::exceptional_machine::TraceStep],limit:usize)->Result<AttemptReport,Diagnostic>{audit_attempts(t,crate::mir::accounting_layout(),&mut limit.min(20_000_000))}

/// Restricted allocation-rejection audit: control projection, instruction counts,
/// aggregate operands and graph accounting. Other failure kinds are unsupported.
pub fn audit_failure(m:&crate::mir::Mir,t:&[crate::exceptional_machine::TraceStep],limit:usize)->Result<AttemptReport,Diagnostic>{
 let mut b=limit.min(20_000_000);audit_failure_budget(m,t,&mut b)
}
pub(crate) fn audit_failure_budget(m:&crate::mir::Mir,t:&[crate::exceptional_machine::TraceStep],b:&mut usize)->Result<AttemptReport,Diagnostic>{
 crate::exceptional_machine::audit_failure_prefix(m,t,b)?;
 let r=audit_attempts(t,crate::mir::accounting_layout(),b)?;
 if r.rejected!=1{return Err(invalid())}
 for s in t{
  spend(b,1+s.allocation_attempts.len())?;
  let i=m.blocks.get(s.block).and_then(|block|block.instructions.get(s.instruction));
  let count=crate::heap_provenance::expected(i);let n=s.allocation_attempts.len();
  if if s.resource_failure.is_some(){n==0||n>count}else{n!=count}{return Err(invalid())}
  if matches!(i,Some(crate::mir::Inst::List(..)|crate::mir::Inst::Wrap(..)|crate::mir::Inst::Record(..)|crate::mir::Inst::Enum(..))){
   let (uses,_)=crate::mir::operands(i.ok_or_else(invalid)?);let hs=s.frame_handles.last().ok_or_else(invalid)?;
   spend(b,uses.len().saturating_mul(hs.len().max(1)))?;
   let edges:Vec<_>=uses.iter().filter_map(|v|hs.iter().find(|x|x.0==*v).map(|x|x.1)).collect();
   if s.allocation_attempts.first().map(|a|&a.edges)!=Some(&edges){return Err(invalid())}
  }
 }
 Ok(r)
}

/// Diagnostic token identity is scoped to one execution and one allocation attempt.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Ownership {Created,Protected,Committed(Handle),Transferred{handle:Handle,destination:usize},TransferredToObject{handle:Handle,owner:Handle},Released(Handle),Aborted}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct OwnershipEvent {pub sequence:usize,pub frame:usize,pub allocation:usize,pub ordinal:usize,pub state:Ownership}
pub(crate) fn emit(s:&mut crate::exceptional_machine::TraceStep,frame:usize,allocation:usize,state:Ownership){
 let event=OwnershipEvent{sequence:s.sequence,frame,allocation,ordinal:s.ownership_events.len(),state};s.ownership_events.push(event);
}
/// Reconstruct per-instruction token dispositions, including file wrapper intermediates.
/// Released denotes logical ownership relinquishment, not physical reclamation.
pub(crate) fn audit_tokens(m:&crate::mir::Mir,t:&[crate::exceptional_machine::TraceStep],b:&mut usize)->Result<(),Diagnostic>{
 for (index,s) in t.iter().enumerate(){
  spend(b,1+s.ownership_events.len()+s.allocation_attempts.len())?;
  if s.allocation_attempts.is_empty(){if !s.ownership_events.is_empty(){return Err(invalid())}continue}
  if s.terminal.is_some()||s.sequence!=index{return Err(invalid())}
  let i=m.blocks.get(s.block).and_then(|x|x.instructions.get(s.instruction)).ok_or_else(invalid)?;
  let count=crate::heap_provenance::expected(Some(i));let n=s.allocation_attempts.len();let failed=s.resource_failure.is_some();
  if count==0||count>2||n>count||(!failed&&n!=count){return Err(invalid())}
  let d=crate::mir::operands(i).1.ok_or_else(invalid)?;let frame=*s.frame_ids.last().ok_or_else(invalid)?;
  let mut expected=Vec::new();
  let mut push=|allocation,state|{let ordinal=expected.len();expected.push(OwnershipEvent{sequence:index,frame,allocation,ordinal,state});};
  for (j,a) in s.allocation_attempts.iter().enumerate(){
   push(j,Ownership::Created);if a.pressure&&a.after_collection.is_some(){push(j,Ownership::Protected);}
   if let Some(h)=a.handle{push(j,Ownership::Committed(h));}else{if !failed||index+1!=t.len()||j+1!=n{return Err(invalid())}push(j,Ownership::Aborted);}
  }
  let last=s.allocation_attempts.last().ok_or_else(invalid)?;
  if n==2{let h=s.allocation_attempts[0].handle.ok_or_else(invalid)?;if last.edges!=vec![h]||!s.allocation_attempts[0].edges.is_empty(){return Err(invalid())}push(0,match last.handle{Some(owner)=>Ownership::TransferredToObject{handle:h,owner},None=>Ownership::Released(h)});}
  if let Some(h)=last.handle{if failed{return Err(invalid())}push(n-1,Ownership::Transferred{handle:h,destination:d});let next=t.get(index+1).ok_or_else(invalid)?;if next.frame_ids.last()!=Some(&frame)||!next.frame_handles.last().ok_or_else(invalid)?.contains(&(d,h)){return Err(invalid())}}
  else if !failed{return Err(invalid())}
  if s.ownership_events!=expected{return Err(invalid())}
 }
 Ok(())
}
/// File-capable structural success audit; does not claim independent I/O semantics.
pub fn audit_file_ownership(m:&crate::mir::Mir,t:&[crate::exceptional_machine::TraceStep],limit:usize)->Result<AttemptReport,Diagnostic>{
 let mut b=limit.min(20_000_000);crate::heap_provenance::audit_budget(m,t,&mut b)?;let r=audit_attempts(t,crate::mir::accounting_layout(),&mut b)?;audit_tokens(m,t,&mut b)?;Ok(r)
}
/// Restricted OLF failure audit plus runtime token conservation.
pub fn audit_failure_ownership(m:&crate::mir::Mir,t:&[crate::exceptional_machine::TraceStep],limit:usize)->Result<AttemptReport,Diagnostic>{
 let mut b=limit.min(20_000_000);let r=audit_failure_budget(m,t,&mut b)?;audit_tokens(m,t,&mut b)?;crate::cleanup_audit::replay_failure_validated(m,t,&mut b)?;Ok(r)
}

/// Observed at the heap allocation call, not inferred from RUN004.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AllocationFailure { Capacity, Other }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Rollback {pub destination:usize,pub before:Option<crate::mir::Value>,pub after:Option<crate::mir::Value>}

/// PAC v1 diagnostic units, not bytes or a runtime resource limit.
/// One object unit, one unit per UTF-8 byte or logical element, one per edge.
/// No ABI, capacity, alignment or allocator input is used.
pub fn pac_units(payload_units:u64,edges:u64)->Result<u64,Diagnostic>{
 1u64.checked_add(payload_units).and_then(|n|n.checked_add(edges)).ok_or_else(invalid)
}
#[cfg(test)]
#[test]
fn pac_portable_units(){
 assert_eq!(pac_units(0,0).unwrap(),1);
 assert_eq!(pac_units(2,1).unwrap(),4);
 assert_eq!(pac_units(u64::MAX-1,0).unwrap(),u64::MAX);
 assert!(pac_units(u64::MAX,0).is_err());assert!(pac_units(1,u64::MAX).is_err());
}
