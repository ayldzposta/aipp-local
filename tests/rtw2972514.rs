use aiplus::{mir,esl,cleanup_audit};
use aiplus::exceptional_machine::{TraceStep,PanicState};
const LIMIT:usize=10_000_000;
fn trace(src:&str)->(mir::Mir,Vec<TraceStep>){let m=mir::lower(src.as_bytes()).unwrap();let mut t=vec![];let _=mir::run_exceptional_trace(&m,&mut vec![],&mut t);(m,t)}
fn check(r:&esl::Report,t:&[TraceStep])->bool{esl::check_transitions(r,t,&mut {LIMIT}).is_ok()}
#[test]fn boundaries(){let(m,t)=trace("fn main(){print(1)}");let r=esl::saturate(&m,LIMIT).unwrap();assert!(check(&r,&t));assert!(!check(&r,&[]));assert!(!check(&r,&t[..t.len()-1]));let mut x=t.clone();x.push(t[0].clone());let i=x.len()-1;x[i].sequence=i;assert!(!check(&r,&x));let mut x=t.clone();x[0].sequence=1;assert!(!check(&r,&x));}
#[test]fn terminal_witness(){let(m,t)=trace("fn main(){if true{print(1)}else{panic(\"x\")}}");let r=esl::saturate(&m,LIMIT).unwrap();assert!(check(&r,&t));let mut x=t.clone();x.last_mut().unwrap().terminal=Some(PanicState::Unhandled);assert!(!check(&r,&x));}
#[test]fn recursive_chain(){let(m,t)=trace("fn f(n:Int)->Int{if n>0{return f(n-1)};return n}\nfn main(){print(f(3))}");let r=esl::saturate(&m,LIMIT).unwrap();assert!(check(&r,&t));let reference=esl::saturate_reference(&m,LIMIT).unwrap();assert!(esl::same_graph(&r,&reference));}
#[test]fn unwind_chain(){let(m,t)=trace("fn f(){panic(\"x\")}\nfn main(){defer{print(1)};f()}");let r=esl::saturate(&m,LIMIT).unwrap();assert!(check(&r,&t));}
#[test]fn missing_registration(){let(m,t)=trace("fn main(){defer{print(1)};defer{print(2)}}");let mut l=cleanup_audit::audit(&m,&t,LIMIT).unwrap();assert_eq!(l.instances.len(),2);l.instances.pop();assert!(cleanup_audit::validate_terminal(&l,&mut {LIMIT}).is_err());l.instances.clear();assert!(cleanup_audit::validate_terminal(&l,&mut {LIMIT}).is_err());}
