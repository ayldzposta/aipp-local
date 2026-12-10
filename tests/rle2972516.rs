use aiplus::{mir,cleanup_audit};
const LIMIT:usize=10_000_000;
fn fixture(src:&[u8])->(mir::Mir,Vec<aiplus::exceptional_machine::TraceStep>){let m=mir::lower(src).unwrap();let mut t=vec![];let _=mir::run_exceptional_trace(&m,&mut vec![],&mut t);assert!(cleanup_audit::audit(&m,&t,LIMIT).is_ok());(m,t)}
const NORMAL:&[u8]=b"fn main(){defer{print(1)};defer{print(2)}}";
#[test]fn missing_event(){let(m,mut t)=fixture(NORMAL);t.iter_mut().find(|s|!s.lifecycle_events.is_empty()).unwrap().lifecycle_events.clear();assert!(cleanup_audit::audit(&m,&t,LIMIT).is_err());}
#[test]fn duplicate_event(){let(m,mut t)=fixture(NORMAL);let s=t.iter_mut().find(|s|!s.lifecycle_events.is_empty()).unwrap();let e=s.lifecycle_events[0].clone();s.lifecycle_events.push(e);assert!(cleanup_audit::audit(&m,&t,LIMIT).is_err());}
#[test]fn identity_and_order(){let(m,t)=fixture(NORMAL);for field in 0..4{let mut bad=t.clone();let e=&mut bad.iter_mut().find(|s|!s.lifecycle_events.is_empty()).unwrap().lifecycle_events[0];match field{0=>e.frame+=1,1=>e.cleanup+=1,2=>e.registration+=1,_=>e.ordinal+=1}assert!(cleanup_audit::audit(&m,&bad,LIMIT).is_err());}}
#[test]fn reason_mutation(){let(m,mut t)=fixture(NORMAL);let e=t.iter_mut().flat_map(|s|s.lifecycle_events.iter_mut()).find(|e|e.event.reason.is_some()).unwrap();e.event.reason=Some(mir::CleanupReason::Unwind);assert!(cleanup_audit::audit(&m,&t,LIMIT).is_err());}
#[test]fn ledger_contract(){assert!(cleanup_audit::validate_terminal(&cleanup_audit::Ledger::default(),&mut {LIMIT}).is_err());let(m,t)=fixture(b"fn main(){print(1)}");let l=cleanup_audit::audit(&m,&t,LIMIT).unwrap();assert!(l.instances.is_empty());assert!(cleanup_audit::validate_terminal(&l,&mut {LIMIT}).is_ok());}
#[test]fn multi_frame_unwind(){fixture(b"fn f(){defer{print(2)};panic(\"x\")}\nfn main(){defer{print(1)};f()}");}
#[test]fn double_panic_order(){let(m,t)=fixture(b"fn main(){defer{print(1)};defer{panic(\"y\")};panic(\"x\")}");let mut bad=t.clone();let s=bad.iter_mut().find(|s|s.lifecycle_events.len()>1).unwrap();s.lifecycle_events.swap(0,1);assert!(cleanup_audit::audit(&m,&bad,LIMIT).is_err());}
