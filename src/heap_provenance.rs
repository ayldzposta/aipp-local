//! Diagnostic allocation ledger for successful traced executions. The ledger
//! reconstructs immutable payload edges; it does not trust collection graphs.
use crate::{Diagnostic,heap::Handle,mir::{self,Mir,Inst},exceptional_machine::{TraceStep,PanicState},safepoint_audit::Safepoint};
use std::collections::{HashMap,HashSet};
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Allocation { pub handle:Handle, pub edges:Vec<Handle>, pub pressure:bool }
#[derive(Debug,Default)]
pub struct Report { pub allocations:usize, pub collections:usize, pub reclaimed:usize }
fn invalid()->Diagnostic{Diagnostic{code:"MIR002",start:0,end:0,message:"invalid heap provenance evidence"}}
fn charge(b:&mut usize,n:usize)->Result<(),Diagnostic>{*b=b.checked_sub(n).ok_or(Diagnostic{code:"SRA001",start:0,end:0,message:"heap provenance budget exceeded"})?;Ok(())}
#[derive(Default)]
pub(crate) struct Heap { live:HashMap<Handle,Vec<Handle>>, issued:HashSet<Handle> }
impl Heap {
 pub(crate) fn allocate(&mut self,a:&Allocation,b:&mut usize)->Result<(),Diagnostic>{
  charge(b,1+a.edges.len())?;
  if self.issued.contains(&a.handle)||a.edges.iter().any(|h|!self.live.contains_key(h)){return Err(invalid())}
  self.issued.insert(a.handle);self.live.insert(a.handle,a.edges.clone());Ok(())
 }
 pub(crate) fn collect(&mut self,e:&Safepoint,temporary:&[Handle],b:&mut usize)->Result<usize,Diagnostic>{
  charge(b,1+e.roots.len()+e.graph.len()+e.survivors.len()+temporary.len()+self.live.len())?;
  if e.temporary!=temporary{return Err(invalid())}
  let roots:HashSet<_>=e.roots.iter().copied().collect();
  if temporary.iter().any(|h|!roots.contains(h)){return Err(invalid())}
  let mut seen=HashSet::new();let mut work=e.roots.clone();
  while let Some(h)=work.pop(){charge(b,1)?;if seen.insert(h){let edges=self.live.get(&h).ok_or_else(invalid)?;charge(b,edges.len())?;work.extend(edges.iter().copied());}}
  let mut graph=HashMap::new();for (h,edges) in &e.graph{charge(b,1+edges.len())?;if graph.insert(*h,edges).is_some()||!seen.contains(h)||self.live.get(h)!=Some(edges){return Err(invalid())}}
  if graph.len()!=seen.len()||e.survivors.len()!=seen.len()||e.survivors.iter().copied().collect::<HashSet<_>>()!=seen{return Err(invalid())}
  let before=self.live.len();self.live.retain(|h,_|seen.contains(h));Ok(before-self.live.len())
 }
}
pub(crate) fn expected(i:Option<&Inst>)->usize{match i{
 Some(Inst::FileOpen(..)|Inst::FileRead(..))=>2,
 Some(Inst::Text(..)|Inst::List(..)|Inst::Wrap(..)|Inst::Record(..)|Inst::Enum(..))=>1,
 Some(Inst::Builtin(_,op,_,_)) if matches!(op.as_str(),"to_string"|"replace"|"push"|"pop")=>1,
 Some(Inst::StringOp(_,op,_)) if op=="trim"=>1,
 _=>0}}
/// Strict successful-run audit. Periodic schedule is the non-adaptive trace
/// contract. Resource operations disable periodic pruning. Other fallback
/// modes are deliberately not certified by this restricted verifier.
pub fn audit(m:&Mir,t:&[TraceStep],limit:usize)->Result<Report,Diagnostic>{
 audit_budget(m,t,&mut limit.min(20_000_000))
}
pub(crate) fn audit_budget(m:&Mir,t:&[TraceStep],budget:&mut usize)->Result<Report,Diagnostic>{
 crate::safepoint_audit::audit_budget(m,t,budget)?;
 if t.last().and_then(|s|s.terminal)!=Some(PanicState::Finished){return Err(invalid())}
 let managed=m.slots.iter().any(|ty|crate::independent_liveness::typed_state(ty).may_managed());
 let files=m.blocks.iter().flat_map(|b|&b.instructions).any(|i|matches!(i,Inst::FileOpen(..)|Inst::FileRead(..)|Inst::FileClose(..)|Inst::FileClosed(..)));
 let mut heap=Heap::default();let mut report=Report::default();
 for pair in t.windows(2){let s=&pair[0];let n=&pair[1];charge(budget,1)?;
  let i=m.blocks[s.block].instructions.get(s.instruction);
  if s.allocations.len()!=expected(i){return Err(invalid())}
  for handles in &s.frame_handles{charge(budget,handles.len())?;if handles.iter().any(|(_,h)|!heap.live.contains_key(h)){return Err(invalid())}}
  let mut events=s.safepoints.iter();
  if managed&&!files&&(s.sequence+1)%256==0{let e=events.next().ok_or_else(invalid)?;if e.pressure{return Err(invalid())}report.reclaimed+=heap.collect(e,&[],budget)?;report.collections+=1;}
  for (index,a) in s.allocations.iter().enumerate(){
   // Independently derive aggregate edges from instruction operands.
   if index==0 && matches!(i,Some(Inst::List(..)|Inst::Wrap(..)|Inst::Record(..)|Inst::Enum(..))){
    let (uses,_)=mir::operands(i.ok_or_else(invalid)?);let handles=s.frame_handles.last().ok_or_else(invalid)?;
    let edges:Vec<_>=uses.iter().filter_map(|v|handles.iter().find(|x|x.0==*v).map(|x|x.1)).collect();
    if edges!=a.edges{return Err(invalid())}
   }
   if index==1&&matches!(i,Some(Inst::FileOpen(..)|Inst::FileRead(..)))&&a.edges!=vec![s.allocations[0].handle]{return Err(invalid())}
   if a.pressure{let e=events.next().ok_or_else(invalid)?;if !e.pressure{return Err(invalid())}report.reclaimed+=heap.collect(e,&a.edges,budget)?;report.collections+=1;}
   heap.allocate(a,budget)?;report.allocations+=1;
  }
  if events.next().is_some(){return Err(invalid())}
  if let Some(Inst::Copy(d,a))=i {
   let source=s.frame_handles.last().and_then(|hs|hs.iter().find(|x|x.0==*a)).map(|x|x.1);
   let dest=n.frame_handles.last().and_then(|hs|hs.iter().find(|x|x.0==*d)).map(|x|x.1);
   if source!=dest{return Err(invalid())}
  }
  if let (Some(a),Some(i))=(s.allocations.last(),i){if let Some(d)=mir::operands(i).1{if n.depth!=s.depth||n.frame_handles.last().and_then(|hs|hs.iter().find(|x|x.0==d)).map(|x|x.1)!=Some(a.handle){return Err(invalid())}}}
 }
 if t.last().is_some_and(|s|!s.allocations.is_empty()){return Err(invalid())}Ok(report)
}

#[cfg(test)]
mod tests {
 use super::*;
 #[test] fn temporary_release_and_stale_edges(){
  let mut actual=crate::heap::Heap::new(10);let h=actual.alloc(vec![]).unwrap();let dead=actual.alloc(vec![]).unwrap();
  let mut heap=Heap::default();let mut b=1000;
  for handle in [h,dead]{heap.allocate(&Allocation{handle,edges:vec![],pressure:false},&mut b).unwrap();}
  let event=Safepoint{roots:vec![h],temporary:vec![h],graph:vec![(h,vec![])],survivors:vec![h],pressure:true};
  let mut forged=event.clone();forged.temporary.clear();assert!(heap.collect(&forged,&[h],&mut b).is_err());
  assert_eq!(heap.collect(&event,&[h],&mut b).unwrap(),1);
  assert!(heap.allocate(&Allocation{handle:dead,edges:vec![],pressure:false},&mut b).is_err());
  let fresh=actual.alloc(vec![]).unwrap();assert!(heap.allocate(&Allocation{handle:fresh,edges:vec![dead],pressure:false},&mut b).is_err());
 }
}
