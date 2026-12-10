//! Opt-in collector boundary evidence; no changes to heap policy or backend.
use crate::{Diagnostic,heap::Handle,mir::{Mir,Inst},exceptional_machine::TraceStep};
use std::collections::{HashMap,HashSet};
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Safepoint{pub roots:Vec<Handle>,pub temporary:Vec<Handle>,pub graph:Vec<(Handle,Vec<Handle>)>,pub survivors:Vec<Handle>,pub pressure:bool}
fn invalid()->Diagnostic{Diagnostic{code:"MIR002",start:0,end:0,message:"invalid safepoint evidence"}}
fn charge(b:&mut usize,n:usize)->Result<(),Diagnostic>{*b=b.checked_sub(n).ok_or(Diagnostic{code:"SRA001",start:0,end:0,message:"safepoint audit budget exceeded"})?;Ok(())}
/// Verify closure and survival of all required handles, not merely root counts.
pub fn verify_event(e:&Safepoint,required:&[Handle],budget:&mut usize)->Result<(),Diagnostic>{
 charge(budget,e.roots.len()+e.temporary.len()+e.graph.len()+e.survivors.len()+required.len())?;
 let roots:HashSet<_>=e.roots.iter().copied().collect();let survivors:HashSet<_>=e.survivors.iter().copied().collect();
 if required.iter().chain(&e.temporary).any(|h|!roots.contains(h)){return Err(invalid())}
 let mut graph=HashMap::new();for (h,edges) in &e.graph{charge(budget,edges.len()+1)?;if graph.insert(*h,edges).is_some(){return Err(invalid())}}
 let mut seen=HashSet::new();let mut work=e.roots.clone();while let Some(h)=work.pop(){charge(budget,1)?;if !seen.insert(h){continue}if !survivors.contains(&h){return Err(invalid())}let edges=graph.get(&h).ok_or_else(invalid)?;charge(budget,edges.len())?;work.extend(edges.iter().copied());}
 if seen.len()!=graph.len()||seen!=survivors{return Err(invalid())}Ok(())
}
/// Validate actual collection observations against independent instruction liveness.
/// Completeness of event emission and provenance of payload edges remain separate obligations.
pub fn audit(m:&Mir,t:&[TraceStep],limit:usize)->Result<usize,Diagnostic>{
 audit_budget(m,t,&mut limit.min(20_000_000))
}
pub(crate) fn audit_budget(m:&Mir,t:&[TraceStep],budget:&mut usize)->Result<usize,Diagnostic>{
 crate::cleanup_audit::audit_budget(m,t,budget)?;let maps=crate::independent_liveness::solve(m,budget)?;let mut count=0;let mut previous:Vec<usize>=vec![];let mut next_id=0;
 for s in t{charge(budget,1+s.depth)?;if s.terminal.is_some(){if !s.frame_ids.is_empty()||!s.cleanup_ids.is_empty()||!s.resume_ids.is_empty()||!s.frame_handles.is_empty()||!s.safepoints.is_empty(){return Err(invalid())}continue}
 if s.frame_ids.len()!=s.depth||s.frame_handles.len()!=s.depth{return Err(invalid())}
 let common=previous.len().min(s.depth);if previous[..common]!=s.frame_ids[..common]{return Err(invalid())}for &id in &s.frame_ids[common..]{if id!=next_id{return Err(invalid())}next_id+=1;}previous=s.frame_ids.clone();
 for (slots,handles) in s.frame_roots.iter().zip(&s.frame_handles){charge(budget,handles.len()+1)?;if !slots.iter().copied().eq(handles.iter().map(|x|x.0)){return Err(invalid())}}
 for e in &s.safepoints{let mut required=vec![];for (level,handles) in s.frame_handles.iter().enumerate(){for &(v,h) in handles{charge(budget,1)?;if level+1<s.depth||s.pending||!s.continuations.is_empty()||maps[s.block][s.instruction].binary_search(&v).is_ok(){required.push(h);}}}
 // Aggregate construction operands are prospective payload edges; check their identities independently.
 if e.pressure{if let Some(i)=m.blocks[s.block].instructions.get(s.instruction){if matches!(i,Inst::List(..)|Inst::Wrap(..)|Inst::Record(..)|Inst::Enum(..)){let (uses,_)=crate::mir::operands(i);for v in uses{if let Some((_,h))=s.frame_handles.last().unwrap().iter().find(|x|x.0==v){if !e.temporary.contains(h){return Err(invalid())}}}}}}
 verify_event(e,&required,budget)?;count+=1;}
 }Ok(count)
}
