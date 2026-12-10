use aiplus::{mir,exceptional_machine::explore};
#[test] fn normal_cleanup(){let m=mir::lower(b"fn main(){defer{print(1)};print(2)}").unwrap();let r=explore(&m,8,1000000).unwrap();assert!(r.returned);assert!(!r.complete);}
#[test] fn unwind_cleanup(){let m=mir::lower(b"fn main(){defer{print(1)};panic(\"x\")}").unwrap();let r=explore(&m,8,1000000).unwrap();assert!(r.unhandled);assert!(!r.returned);}
#[test] fn double_panic(){let m=mir::lower(b"fn main(){defer{panic(\"y\")};panic(\"x\")}").unwrap();assert!(explore(&m,8,1000000).unwrap().aborted);}
#[test] fn recursive_cutoff(){let m=mir::lower(b"fn f(n:Int){if n>0{f(n-1)}}\nfn main(){f(3)}").unwrap();let r=explore(&m,4,1000000).unwrap();assert!(r.depth_cutoff);assert!(!r.complete);}
#[test] fn budget_fail_closed(){let m=mir::lower(b"fn main(){print(1)}").unwrap();assert_eq!(explore(&m,8,0).unwrap_err().code,"SRA001");}
#[test] fn call_during_unwind(){let m=mir::lower(b"fn f(){defer{print(2)};print(1)}\nfn main(){defer{f()};panic(\"x\")}").unwrap();let r=explore(&m,8,1000000).unwrap();assert!(r.unhandled);assert!(!r.aborted);let mut output=vec![];assert_eq!(mir::run(&m,&mut output).unwrap_err().code,"RUN006");}
#[test] fn malformed_cleanup(){let mut m=mir::lower(b"fn main(){defer{print(1)};print(2)}").unwrap();let b=m.blocks.iter_mut().find(|b|matches!(b.term.as_ref(),Some(mir::Term::CleanupEnd))).unwrap();b.term=Some(mir::Term::Return);assert_eq!(explore(&m,8,1000000).unwrap_err().code,"MIR002");}
