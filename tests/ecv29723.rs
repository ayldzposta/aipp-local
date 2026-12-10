use aiplus::{mir::{self,Inst},semantic::Type,exceptional,runtime};
#[test] fn managed_error_payload(){
 let mut m=mir::lower(b"fn f()->Result[Int,List[Int]]{return Err([42])}\nfn g()->Result[Int,List[Int]]{defer{var i=0;while i<5500{let x=[[i]];i+=1};print(7)};let x=f()?;return Ok(x)}\nfn main(){let result=g();print(8)}").unwrap();
 let (block,pos,d)=m.blocks[0].instructions.iter().enumerate().find_map(|(i,x)|if let Inst::Invoke(Some(d),_,_,_)=x{Some((0,i,*d))}else{None}).expect("main result call");
 let a=m.slots.len();m.slots.extend([Type::List(Box::new(Type::Int)),Type::Int,Type::Int]);
 m.blocks[block].instructions.splice(pos+1..pos+1,[Inst::ResultValue(a,d,false),Inst::Const(a+1,mir::Value::Int(0)),Inst::Index(a+2,a,a+1,(0,0)),Inst::Print(a+2)]);
 let mut out=vec![];mir::run(&m,&mut out).unwrap();assert_eq!(out,b"7\n42\n8\n");
}
#[test] fn cleanup_paths(){
 let s=b"fn f(n:Int)->Int{defer{print(1)};if n==0{defer{print(2)};return 9};return 8}\nfn main(){print(f(0));print(f(1));var i=0;while i<2{defer{print(i)};i+=1}}";
 let mut a=vec![];let mut b=vec![];runtime::run(s,&mut a).unwrap();mir::run(&mir::lower(s).unwrap(),&mut b).unwrap();assert_eq!(a,b"2\n1\n9\n1\n8\n1\n2\n");assert_eq!(a,b);
}
#[test] fn reject_unbalanced_cleanup_return(){
 let mut m=mir::lower(b"fn main(){defer{print(1)};print(2)}").unwrap();
 let b=m.blocks.iter_mut().find(|b|b.instructions.iter().any(|i|matches!(i,Inst::RunCleanup(_)))).unwrap();b.instructions.retain(|i|!matches!(i,Inst::RunCleanup(_)));assert_eq!(mir::verify(&m).unwrap_err().code,"MIR002");
}
#[test] fn unwind_projection(){
 let m=mir::lower(b"fn f(){panic(\"x\")}\nfn main(){defer{print(1)};f()}").unwrap();let r=exceptional::analyze(&m).unwrap();
 for k in [exceptional::Kind::Call,exceptional::Kind::CallContinuation,exceptional::Kind::AbortUnwind,exceptional::Kind::UnwindExit]{assert!(r.edges.iter().any(|e|e.kind==k));}assert!(!r.complete);
}
