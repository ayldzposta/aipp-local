//! Independent bounded scalar loop replay; direct heap rejection fixtures.
use aiplus::{mir::{self,Mir,Block,Inst,Term,Value},semantic::Type,exceptional_machine::{TraceStep,PanicState},heap::{GraphHeap,HeapError}};
const FUEL:usize=100_000;
fn program(n:usize)->Mir{Mir{slots:vec![Type::Int],blocks:vec![Block{instructions:(0..n).map(|_|Inst::Const(0,Value::Int(7))).collect(),term:Some(Term::Jump(0))}]}}
fn observed(m:&Mir)->(Vec<TraceStep>,Vec<u8>,Option<&'static str>){let mut t=vec![];let mut o=vec![];let e=mir::run_exceptional_trace(m,&mut o,&mut t).err().map(|e|e.code);(t,o,e)}
// Closed single-block scalar loop. Derive instruction position from MIR, never trace.
fn check(m:&Mir,t:&[TraceStep],out:&[u8],error:Option<&str>)->bool{
 if m.slots!=vec![Type::Int]||m.blocks.len()!=1||!matches!(m.blocks[0].term.as_ref(),Some(Term::Jump(0)))||!m.blocks[0].instructions.iter().all(|i|matches!(i,Inst::Const(0,Value::Int(_))))||mir::verify(m).is_err(){return false}
 let period=m.blocks[0].instructions.len()+1;
 if t.len()!=FUEL+1||!out.is_empty()||error!=Some("RUN004"){return false}
 t.iter().enumerate().all(|(i,s)|s.sequence==i&&s.block==0&&s.instruction==i%period&&s.depth==1&&s.frame_ids==[0]&&s.terminal.is_none()&&s.resource_failure==(if i==FUEL{Some("RUN004")}else{None})&& !s.pending&&s.active.is_empty()&&s.continuations.is_empty()&&s.payload_values.is_empty()&&s.return_transfer.is_none()&&s.frame_roots.len()==1&&s.frame_roots[0].is_empty()&&s.frame_handles.len()==1&&s.frame_handles[0].is_empty()&&s.cleanup_ids.len()==1&&s.cleanup_ids[0].is_empty()&&s.resume_ids.len()==1&&s.resume_ids[0].is_empty()&&s.managed_slots.is_empty()&&s.safepoints.is_empty()&&s.allocations.is_empty()&&s.allocation_attempts.is_empty()&&s.allocation_failure.is_none()&&s.rollback.is_none()&&s.resource_events.is_empty()&&s.ownership_events.is_empty()&&s.lifecycle_events.is_empty())
}
fn mutate(f:impl FnOnce(&mut Vec<TraceStep>)){let m=program(2);let(mut t,o,e)=observed(&m);assert!(check(&m,&t,&o,e));f(&mut t);assert!(!check(&m,&t,&o,e));}
#[test]fn fuel_empty_loop(){let m=program(0);let(t,o,e)=observed(&m);assert!(check(&m,&t,&o,e));}
#[test]fn fuel_instruction_boundary(){let m=program(2);let(t,o,e)=observed(&m);assert!(check(&m,&t,&o,e));assert_eq!(t.last().unwrap().instruction,1);}
#[test]fn fuel_terminator_boundary(){let m=program(10);let(t,o,e)=observed(&m);assert!(check(&m,&t,&o,e));assert_eq!(t.last().unwrap().instruction,10);}
#[test]fn missing_failure(){mutate(|t|t.last_mut().unwrap().resource_failure=None)}
#[test]fn duplicate_failure(){mutate(|t|t[1].resource_failure=Some("RUN004"))}
#[test]fn false_success(){mutate(|t|t.last_mut().unwrap().terminal=Some(PanicState::Finished))}
#[test]fn premature_failure(){mutate(|t|{t.pop();t.last_mut().unwrap().resource_failure=Some("RUN004");})}
#[test]fn trailing_row(){mutate(|t|{let mut s=t.last().unwrap().clone();s.sequence+=1;t.push(s);})}
#[test]fn wrong_code(){mutate(|t|t.last_mut().unwrap().resource_failure=Some("RUN006"))}
#[test]fn coordinated_position(){mutate(|t|{let s=t.last_mut().unwrap();s.block=1;s.instruction=0;s.frame_ids[0]=9;})}
#[test]fn pending_mutation(){mutate(|t|t.last_mut().unwrap().pending=true)}
#[test]fn unsupported(){let mut m=program(1);m.blocks[0].instructions.push(Inst::Print(0));assert!(!check(&m,&[],b"",Some("RUN004")));}
#[test]fn zero_objects(){let mut h=GraphHeap::new(0);assert_eq!(h.alloc_value(vec![],0,1u32),Err(HeapError::Limit));assert_eq!((h.live(),h.bytes()),(0,0));}
#[test]fn object_limit_identity(){let mut h=GraphHeap::new(1);let a=h.alloc_value(vec![],0,7u32).unwrap();let b=h.bytes();assert_eq!(h.alloc_value(vec![a],0,8),Err(HeapError::Limit));assert_eq!((h.live(),h.bytes(),h.get_value(a)),(1,b,Some(&7)));}
#[test]fn overflow_rejection(){let mut h=GraphHeap::new(2);let a=h.alloc_value(vec![],0,7u32).unwrap();let b=h.bytes();assert_eq!(h.alloc_value(vec![a],usize::MAX,8),Err(HeapError::Limit));assert_eq!((h.live(),h.bytes(),h.get_value(a)),(1,b,Some(&7)));}
#[test]fn byte_limit(){let mut probe=GraphHeap::new(1);probe.alloc_value(vec![],0,0u32).unwrap();let b=probe.bytes();let mut h=GraphHeap::with_budget(2,b);let a=h.alloc_value(vec![],0,7u32).unwrap();assert_eq!(h.alloc_value(vec![],0,8),Err(HeapError::Limit));assert_eq!((h.live(),h.bytes(),h.get_value(a)),(1,b,Some(&7)));}
#[test]fn rejected_edge_update(){let mut probe=GraphHeap::new(1);probe.alloc_value(vec![],0,0u32).unwrap();let b=probe.bytes();let mut h=GraphHeap::with_budget(2,2*b);let a=h.alloc_value(vec![],0,7u32).unwrap();let c=h.alloc_value(vec![],0,8).unwrap();assert_eq!(h.set_edges(c,vec![a]),Err(HeapError::Limit));assert_eq!(h.bytes(),2*b);assert_eq!(h.collect(&[c]).unwrap(),1);assert!(!h.contains(a));assert_eq!(h.get_value(c),Some(&8));}
#[test]fn rejection_then_recovery(){let mut h=GraphHeap::new(1);let a=h.alloc_value(vec![],0,7u32).unwrap();for _ in 0..16{assert_eq!(h.alloc_value(vec![],0,8),Err(HeapError::Limit));}assert_eq!(h.collect(&[]).unwrap(),1);let b=h.alloc_value(vec![],0,9).unwrap();assert_ne!(a,b);assert_eq!(h.get_value(b),Some(&9));}
