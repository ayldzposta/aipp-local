use aiplus::{mir,semantic_correspondence as usc,exceptional_machine::TraceStep,resource_accounting as ra};
const LIMIT:usize=20_000_000;
fn trace()->(mir::Mir,Vec<TraceStep>,Vec<u8>){let m=mir::lower(b"fn main(){let a=[42];let b=[a];print(b[0][0])}").unwrap();let mut t=vec![];let mut o=vec![];mir::run_exceptional_trace(&m,&mut o,&mut t).unwrap();(m,t,o)}
#[test]fn integrated(){let(m,t,o)=trace();usc::audit_ownership(&m,&t,&o,LIMIT).unwrap();assert_eq!(ra::audit_runtime_attempts(&t,LIMIT).unwrap().committed,2);}
#[test]fn missing_attempt(){let(m,mut t,o)=trace();t.iter_mut().find(|s|!s.allocation_attempts.is_empty()).unwrap().allocation_attempts.clear();usc::audit_roots(&m,&t,&o,LIMIT).unwrap();assert!(usc::audit_ownership(&m,&t,&o,LIMIT).is_err());}
#[test]fn duplicate_attempt(){let(_,mut t,_)=trace();let s=t.iter_mut().find(|s|!s.allocation_attempts.is_empty()).unwrap();s.allocation_attempts.push(s.allocation_attempts[0].clone());assert!(ra::audit_runtime_attempts(&t,LIMIT).is_err());}
#[test]fn byte_mutation(){let(_,mut t,_)=trace();let a=&mut t.iter_mut().find(|s|!s.allocation_attempts.is_empty()).unwrap().allocation_attempts[0];a.after=Some(a.after.unwrap()+1);assert!(ra::audit_runtime_attempts(&t,LIMIT).is_err());}
#[test]fn terminal_injection(){let(_,mut t,_)=trace();let a=t.iter().find_map(|s|s.allocation_attempts.first()).unwrap().clone();t.last_mut().unwrap().allocation_attempts.push(a);assert!(ra::audit_runtime_attempts(&t,LIMIT).is_err());}
#[test]fn budget(){let(m,t,o)=trace();let r=usc::audit_ownership(&m,&t,&o,LIMIT).unwrap();assert!(matches!(usc::audit_ownership(&m,&t,&o,LIMIT-r.remaining_budget-1),Err(usc::Failure::BudgetExceeded(_))));}
