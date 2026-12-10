use aiplus::{mir,esl,semantic_correspondence as usc};
const LIMIT:usize=10_000_000;
fn check(src:&str){let m=mir::lower(src.as_bytes()).unwrap();let mut t=vec![];let mut out=vec![];let _=mir::run_exceptional_trace(&m,&mut out,&mut t);usc::audit_typed(&m,&t,&out,LIMIT).unwrap();}
#[test]fn typed_return(){check("fn f(n:Int)->Int{defer{print(n)};return n}\nfn main(){print(f(3))}");}
#[test]fn typed_unwind(){check("fn main(){defer{print(7)};panic(\"x\")}");}
#[test]fn recursive_dependency(){let m=mir::lower(b"fn f(n:Int)->Int{if n>0{return f(n-1)};return n}\nfn main(){print(f(3))}").unwrap();let r=esl::saturate(&m,LIMIT).unwrap();assert!(r.main.returned&&r.dependency_edges>=2);}
#[test]fn typed_result(){check("fn f()->Result[Int,List[Int]]{return Err([42])}\nfn g()->Result[Int,List[Int]]{defer{print(7)};let x=f()?;return Ok(x)}\nfn main(){g()}");}
#[test]fn shared_budget(){let m=mir::lower(b"fn main(){print(1)}").unwrap();assert!(matches!(usc::audit_typed(&m,&[],&[],0),Err(usc::Failure::BudgetExceeded(_))));}
