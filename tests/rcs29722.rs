use aiplus::{heap::{Heap,HeapError},mir::{self,Block,Inst,Term,Value},runtime,semantic::Type};
#[test] fn stale_and_foreign_handles(){
 let mut a=Heap::new(4);let mut b=Heap::new(4);
 let h=a.alloc(vec![]).unwrap();let foreign=b.alloc(vec![]).unwrap();
 assert_eq!(a.alloc(vec![foreign]),Err(HeapError::InvalidHandle));
 assert_eq!(a.collect(&[foreign]),Err(HeapError::InvalidHandle));
 a.collect(&[]).unwrap();let replacement=a.alloc(vec![]).unwrap();
 assert_ne!(h,replacement);assert_eq!(a.set_edges(replacement,vec![h]),Err(HeapError::InvalidHandle));
 assert_eq!(a.collect(&[h]),Err(HeapError::InvalidHandle));assert!(a.contains(replacement));
}
#[test] fn forged_mir_handle(){
 let mut heap=Heap::new(1);let h=heap.alloc(vec![]).unwrap();
 let m=mir::Mir{slots:vec![Type::String],blocks:vec![Block{instructions:vec![Inst::Const(0,Value::Managed(h))],term:Some(Term::Return)}]};
 assert_eq!(mir::verify(&m).unwrap_err().code,"MIR002");
}
#[test] fn nested_double_panic(){
 let s=b"fn g(){defer{print(99)};panic(\"second\")}\nfn main(){defer{print(88)};defer{g()};panic(\"first\")}";
 let mut a=vec![];let mut b=vec![];
 assert_eq!(runtime::run(s,&mut a).unwrap_err().code,"RUN006");
 assert_eq!(mir::run(&mir::lower(s).unwrap(),&mut b).unwrap_err().code,"RUN006");
 assert!(a.is_empty());assert_eq!(a,b);
}
#[test] fn verifier_work_limit(){
 let n=1024;let m=mir::Mir{slots:vec![Type::Int;4096],blocks:(0..n).map(|i|Block{instructions:vec![],term:Some(if i+1<n{Term::Jump(i+1)}else{Term::Return})}).collect()};
 assert_eq!(mir::verify(&m).unwrap_err().code,"SRA001");
}
#[test] fn managed_return_survives_cleanup_pressure(){
 let s=b"fn f()->List[Int]{defer{var i=0;while i<5500{let x=[[i]];i+=1}};return [42]}\nfn main(){let a=f();print(a[0])}";
 let mut a=vec![];let mut b=vec![];runtime::run(s,&mut a).unwrap();mir::run(&mir::lower(s).unwrap(),&mut b).unwrap();assert_eq!(a,b"42\n");assert_eq!(a,b);
}
#[test] fn propagated_managed_error_survives_cleanup(){
 let s=b"fn f()->Result[Int,List[Int]]{return Err([42])}\nfn g()->Result[Int,List[Int]]{defer{var i=0;while i<5500{let x=[[i]];i+=1};print(7)};let x=f()?;return Ok(x)}\nfn main(){g();print(8)}";
 let mut a=vec![];let mut b=vec![];runtime::run(s,&mut a).unwrap();mir::run(&mir::lower(s).unwrap(),&mut b).unwrap();assert_eq!(a,b"7\n8\n");assert_eq!(a,b);
}
