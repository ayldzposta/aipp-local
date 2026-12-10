use aiplus::{mir,esl::{self,Temporary::*}};
fn run(s:&str)->esl::Report{esl::saturate(&mir::lower(s.as_bytes()).unwrap(),10_000_000).unwrap()}
#[test]fn normal(){let r=run("fn main(){defer{print(1)};print(2)}");assert!(r.main.returned);assert!(r.registrations>0&&r.completions>0);assert!(!r.complete);}
#[test]fn unwind(){let r=run("fn main(){defer{print(1)};panic(\"x\")}");assert!(r.main.unhandled);assert!(!r.main.returned);}
#[test]fn recursive(){let r=run("fn f(n:Int)->Int{if n>0{return f(n-1)};return n}\nfn main(){print(f(3))}");assert!(r.main.returned);assert!(r.contexts>=2);}
#[test]fn managed(){let r=run("fn f(a:List[Int])->List[Int]{return a}\nfn main(){let a=[42];let b=f(a);print(b[0])}");assert!(r.main.returned&&r.main.resource_failure);assert!(r.root_obligations.values().any(|v|!v.is_empty()));}
#[test]fn budget(){let m=mir::lower(b"fn main(){print(1)}").unwrap();assert_eq!(esl::saturate(&m,0).unwrap_err().code,"SRA001");}
#[test]fn temporary_protocol(){for (a,b) in [(Created,Registered),(Registered,Protected),(Protected,Committed),(Committed,Transferred),(Transferred,Released)]{esl::temporary_transition(a,b).unwrap();}assert!(esl::temporary_transition(Released,Released).is_err());assert!(esl::temporary_transition(Created,Committed).is_err());}
