//! Bounded production observation projection; not full runtime refinement.
use aiplus::{mir::{self,Value},exceptional_machine::{TraceStep,PanicState},semantic_correspondence::tac_check};
#[derive(Debug,PartialEq,Eq)]
struct Observation { site:(usize,usize), frames:Vec<usize>, terminal:Option<PanicState>, pending:bool, transfer:Option<(usize,usize,usize,Option<Value>,Value)>, handles:Vec<Vec<(usize,aiplus::heap::Handle)>> }
fn alpha(s:&TraceStep)->Observation { Observation{site:(s.block,s.instruction),frames:s.frame_ids.clone(),terminal:s.terminal,pending:s.pending,transfer:s.return_transfer,handles:s.frame_handles.clone()} }
fn stutter(a:&Observation,b:&Observation)->bool {a==b && a.transfer.is_none() && a.terminal.is_none()}
fn run(src:&str)->(mir::Mir,Vec<TraceStep>,Vec<u8>,Option<&'static str>){let m=mir::lower(src.as_bytes()).unwrap();let mut t=vec![];let mut o=vec![];let e=mir::run_exceptional_trace(&m,&mut o,&mut t).err().map(|e|e.code);(m,t,o,e)}
const MANAGED:&str="fn f(a:List[Int])->List[Int]{return a}\nfn main(){let a=[42];let b=[42];let c=f(a);print(c[0]);print(b[0])}";
#[test]fn initial_projection(){let(_,t,_,_)=run(MANAGED);let a=alpha(&t[0]);assert_eq!(a.site,(0,0));assert_eq!(a.frames,vec![0]);assert!(a.terminal.is_none());}
#[test]fn managed_identity_witness(){let(m,t,o,e)=run(MANAGED);assert_eq!(e,None);assert_eq!(o,b"42\n42\n");tac_check(&m,&t,&o,20_000_000).unwrap();let h:Vec<_>=t.iter().flat_map(|s|s.allocations.iter().map(|a|a.handle)).collect();assert_eq!(h.len(),2);assert_ne!(h[0],h[1]);let a=t.iter().map(alpha).find(|a|a.transfer.is_some()).unwrap();assert_eq!(a.transfer.unwrap().4,Value::Managed(h[0]));}
#[test]fn identity_mutation(){let(m,mut t,o,_)=run(MANAGED);let h:Vec<_>=t.iter().flat_map(|s|s.allocations.iter().map(|a|a.handle)).collect();t.iter_mut().find_map(|s|s.return_transfer.as_mut()).unwrap().4=Value::Managed(h[1]);assert!(tac_check(&m,&t,&o,20_000_000).is_err());}
#[test]fn stutter_observation_only(){let(_,t,_,_)=run(MANAGED);let a=alpha(&t[0]);assert!(stutter(&a,&a));let mut b=alpha(&t[0]);b.pending=true;assert!(!stutter(&a,&b));let a=t.iter().map(alpha).find(|a|a.transfer.is_some()).unwrap();assert!(!stutter(&a,&a));}
#[test]fn exceptional_witness(){let(m,t,o,e)=run("fn f()->Int{panic(\"x\");return 42}\nfn main(){print(f())}");assert_eq!(e,Some("RUN006"));assert!(o.is_empty());assert_eq!(alpha(t.last().unwrap()).terminal,Some(PanicState::Unhandled));assert!(t.iter().all(|s|s.return_transfer.is_none()));tac_check(&m,&t,&o,20_000_000).unwrap();}

#[test]fn scalar_output_witness(){let(m,t,o,e)=run("fn f(a:Int)->Int{return a}\nfn main(){print(f(42))}");assert_eq!(e,None);assert_eq!(o,b"42\n");let a=t.iter().map(alpha).find(|a|a.transfer.is_some()).unwrap();assert_eq!(a.transfer.unwrap().4,Value::Int(42));tac_check(&m,&t,&o,20_000_000).unwrap();}
#[test]fn scalar_mutation(){let(m,mut t,o,_)=run("fn f(a:Int)->Int{return a}\nfn main(){print(f(42))}");t.iter_mut().find_map(|s|s.return_transfer.as_mut()).unwrap().4=Value::Int(43);assert!(tac_check(&m,&t,&o,20_000_000).is_err());}
