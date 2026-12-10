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
#[test]fn normal(){fixture("fn main(){defer{print(1)};defer{print(2)};print(3)}",b"3\n2\n1\n",None,P::Finished,&[1,0]);}
#[test]fn nested_unwind(){nested();}
#[test]fn dynamic_registration(){fixture("fn main(){var i=0;while i<3{defer{print(i)};i+=1}}",b"1\n2\n3\n",None,P::Finished,&[0,1,2]);}
#[test]fn interrupted_return(){let(_,t,_)=fixture(RET,b"1\n9\n",Some("RUN006"),P::Unhandled,&[2,1,0]);assert!(t.iter().any(|s|!s.payload_values.is_empty()));assert!(t.iter().all(|s|s.return_transfer.is_none()));}
#[test]fn double_panic(){let(_,t,_)=fixture("fn f(){defer{print(2)};defer{panic(\"second\")};panic(\"first\")}\nfn main(){defer{print(1)};f()}",b"",Some("RUN006"),P::Aborted,&[2]);assert_eq!(t.iter().flat_map(|s|&s.lifecycle_events).filter(|e|e.event.to==L::Aborted).count(),3);}
#[test]fn normal_cleanup_panics(){fixture("fn main(){defer{print(1)};defer{panic(\"first\")}}",b"1\n",Some("RUN006"),P::Unhandled,&[1,0]);}
#[test]fn assert_unwind(){fixture("fn main(){defer{print(1)};assert(false)}",b"1\n",Some("RUN006"),P::Unhandled,&[0]);}
#[test]fn missing_dispatch(){let(m,mut t,o)=nested();let s=t.iter_mut().find(|s|s.lifecycle_events.iter().any(|e|e.event.to==L::Executing)).unwrap();s.lifecycle_events.retain(|e|e.event.to!=L::Executing);assert!(!check(&m,&t,&o,P::Unhandled,&[2,1,0]));}
#[test]fn duplicate_dispatch(){let(m,mut t,o)=nested();let s=t.iter_mut().find(|s|s.lifecycle_events.iter().any(|e|e.event.to==L::Executing)).unwrap();let mut e=s.lifecycle_events.iter().find(|e|e.event.to==L::Executing).unwrap().clone();e.ordinal=s.lifecycle_events.len();s.lifecycle_events.push(e);assert!(!check(&m,&t,&o,P::Unhandled,&[2,1,0]));}
#[test]fn non_lifo(){let(m,mut t,o)=nested();for e in t.iter_mut().flat_map(|s|&mut s.lifecycle_events).filter(|e|e.event.to==L::Executing){if e.registration==2{e.registration=1;}else if e.registration==1{e.registration=2;}}assert!(!check(&m,&t,&o,P::Unhandled,&[1,2,0]));}
#[test]fn coordinated_history(){let(m,mut t,o)=nested();for s in &mut t{for e in &mut s.lifecycle_events{e.registration+=10;}for ids in s.cleanup_ids.iter_mut().chain(s.resume_ids.iter_mut()){for id in ids{*id+=10;}}}assert!(!check(&m,&t,&o,P::Unhandled,&[12,11,10]));}
#[test]fn reason_mutation(){let(m,mut t,o)=nested();t.iter_mut().flat_map(|s|&mut s.lifecycle_events).find(|e|e.event.to==L::Executing).unwrap().event.reason=Some(mir::CleanupReason::Normal);assert!(!check(&m,&t,&o,P::Unhandled,&[2,1,0]));}
#[test]fn terminal_mutation(){let(m,mut t,o)=nested();t.last_mut().unwrap().terminal=Some(P::Aborted);assert!(!check(&m,&t,&o,P::Aborted,&[2,1,0]));}
#[test]fn pending_mutation(){let(m,mut t,o)=nested();t.last_mut().unwrap().pending=true;assert!(!check(&m,&t,&o,P::Unhandled,&[2,1,0]));}
#[test]fn interrupted_transfer_mutation(){let(m,mut t,o)=fixture(RET,b"1\n9\n",Some("RUN006"),P::Unhandled,&[2,1,0]);let p=t.iter().find_map(|s|s.payload_values.first()).copied().unwrap();t.iter_mut().find(|s|!s.payload_values.is_empty()).unwrap().return_transfer=Some((p.0,0,0,None,p.3));assert!(!check(&m,&t,&o,P::Unhandled,&[2,1,0]));}
#[test]fn unsupported(){let(m,t,o)=nested();let mut m=m;m.blocks[0].instructions.push(Inst::PopCleanup);assert!(!check(&m,&t,&o,P::Unhandled,&[2,1,0]));}
