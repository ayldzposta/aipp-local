//! Bounded scalar exceptional fixtures. Expected output and dispatch histories are
//! independent fixture contracts; the frozen independent MIR replay is reused.
use aiplus::{mir::{self,Mir,Inst},semantic::Type,cleanup_audit::{self,Lifecycle as L},exceptional_machine::{TraceStep,PanicState as P}};
fn check(m:&Mir,t:&[TraceStep],o:&[u8],terminal:P,order:&[usize])->bool{
 if t.len()>4096 || !m.slots.iter().all(|x|matches!(x,Type::Int|Type::Bool|Type::Unit)) || !m.blocks.iter().all(|b|b.instructions.iter().all(|i|matches!(i,Inst::Const(..)|Inst::Copy(..)|Inst::Print(..)|Inst::Invoke(..)|Inst::PushCleanup(..)|Inst::RunCleanup(..)|Inst::RunCleanupExit(..)|Inst::Panic(..)|Inst::Assert(..)|Inst::Binary(..)|Inst::BinaryAt(..)))){return false}
 if t.iter().any(|s|s.resource_failure.is_some()||s.allocation_failure.is_some()||s.rollback.is_some()||!s.allocations.is_empty()||!s.allocation_attempts.is_empty()){return false}
 let Some(end)=t.last() else{return false};
 if end.terminal!=Some(terminal)||end.pending||end.block!=0||end.instruction!=0||end.depth!=0||!end.frame_ids.is_empty()||!end.cleanup_ids.is_empty()||!end.resume_ids.is_empty()||!end.active.is_empty()||!end.continuations.is_empty()||!end.frame_roots.is_empty()||!end.frame_handles.is_empty()||!end.managed_slots.is_empty()||!end.payload_values.is_empty()||end.return_transfer.is_some()||!end.safepoints.is_empty()||!end.lifecycle_events.is_empty()||!end.resource_events.is_empty()||!end.ownership_events.is_empty(){return false}
 let ids:Vec<_>=t.iter().flat_map(|s|&s.lifecycle_events).filter(|e|e.event.to==L::Executing).map(|e|e.registration).collect();
 if ids!=order||ids.iter().collect::<std::collections::BTreeSet<_>>().len()!=ids.len(){return false}
 if terminal!=P::Finished&&t.iter().any(|s|s.return_transfer.is_some()){return false} // deliberately excludes successful earlier transfers
 cleanup_audit::dlc_check(m,t,o,20_000_000).is_ok() && aiplus::semantic_correspondence::tac_check(m,t,o,20_000_000).is_ok()
}
const NEST:&str="fn f(){defer{print(2)};defer{print(3)};panic(\"first\")}\nfn main(){defer{print(1)};f()}";
const RET:&str="fn f()->Int{defer{print(1)};defer{panic(\"x\")};return 42}\nfn main(){defer{print(9)};print(f())}";
fn fixture(src:&str,out:&[u8],err:Option<&str>,term:P,order:&[usize])->(Mir,Vec<TraceStep>,Vec<u8>){let m=mir::lower(src.as_bytes()).unwrap();let mut t=vec![];let mut o=vec![];let e=mir::run_exceptional_trace(&m,&mut o,&mut t).err();assert_eq!(e.as_ref().map(|x|x.code),err);assert_eq!(o,out);assert!(check(&m,&t,&o,term,order));(m,t,o)}
fn nested()->(Mir,Vec<TraceStep>,Vec<u8>){fixture(NEST,b"3\n2\n1\n",Some("RUN006"),P::Unhandled,&[2,1,0])}

fn export_case(rows:&mut String, case:usize, t:&[TraceStep]) {
 for s in t { for e in &s.lifecycle_events {
  let kind=match e.event.to {L::Registered=>0,L::Executing=>1,L::Completed=>2,L::Interrupted=>3,L::Aborted=>4};
  rows.push_str(&format!("{} {} {} {}\n",case,e.frame,e.registration,kind));
 }}
}
#[test]fn export_cleanup_witness(){
 let mut rows=String::new();
 let (_,t,_)=fixture("fn main(){defer{print(1)};defer{print(2)};print(3)}",b"3\n2\n1\n",None,P::Finished,&[1,0]);export_case(&mut rows,0,&t);
 let (_,t,_)=nested();export_case(&mut rows,1,&t);
 let (_,t,_)=fixture("fn f(){defer{print(2)};defer{panic(\"second\")};panic(\"first\")}\nfn main(){defer{print(1)};f()}",b"",Some("RUN006"),P::Aborted,&[2]);export_case(&mut rows,2,&t);
 let (_,t,_)=fixture(RET,b"1\n9\n",Some("RUN006"),P::Unhandled,&[2,1,0]);assert!(t.iter().any(|s|!s.payload_values.is_empty()));export_case(&mut rows,3,&t);
 if let Ok(path)=std::env::var("MCB_ECFR_WITNESS_PATH"){std::fs::write(path,rows).unwrap();}
}
