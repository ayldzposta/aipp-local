use aiplus::{mir::{self,Mir,Block,Inst,Term,Value},semantic::Type};
#[test]fn equivalence(){for src in ["fn main(){print(1+2)}","fn main(){var x=0;while x<5{x+=1};print(x)}","fn main(){if true{print(1)}else{print(2)}}","fn main(){let x=1;if true{let x=2;print(x)};print(x)}"]{let mut a=vec![];let mut b=vec![];aiplus::runtime::run(src.as_bytes(),&mut a).unwrap();mir::run(&mir::lower(src.as_bytes()).unwrap(),&mut b).unwrap();assert_eq!(a,b);}}
#[test]fn overflow(){let s=b"fn main(){print(9223372036854775807+1)}";assert_eq!(mir::run(&mir::lower(s).unwrap(),Vec::new()).unwrap_err().code,"RUN002");}
#[test]fn unsupported(){assert_eq!(mir::lower(b"fn main(){print(1.5)}").unwrap_err().code,"MIR001");}
#[test]fn bad_target(){let m=Mir{slots:vec![],blocks:vec![Block{instructions:vec![],term:Some(Term::Jump(1))}]};assert!(mir::verify(&m).is_err());}
#[test]fn bad_type(){let m=Mir{slots:vec![Type::Bool],blocks:vec![Block{instructions:vec![Inst::Const(0,Value::Int(1))],term:Some(Term::Return)}]};assert!(mir::verify(&m).is_err());}
#[test]fn uninitialized_join(){let m=Mir{slots:vec![Type::Bool,Type::Int],blocks:vec![Block{instructions:vec![Inst::Const(0,Value::Bool(true))],term:Some(Term::Branch(0,1,2))},Block{instructions:vec![Inst::Const(1,Value::Int(1))],term:Some(Term::Jump(2))},Block{instructions:vec![Inst::Print(1)],term:Some(Term::Return)}]};assert!(mir::verify(&m).is_err());}
#[test]fn missing_terminator(){assert!(mir::verify(&Mir{slots:vec![],blocks:vec![Block::default()]}).is_err());}

#[test]fn explicit_unit(){let mut out=vec![];mir::run(&mir::lower(b"fn main()->Unit{print(42)}").unwrap(),&mut out).unwrap();assert_eq!(out,b"42\n");}
#[test]fn verifier_limit(){let m=Mir{slots:vec![Type::Int;4097],blocks:vec![Block{instructions:vec![],term:Some(Term::Return)}]};assert_eq!(mir::verify(&m).unwrap_err().code,"MIR002");}

#[test]fn short_circuit(){for (src,expected) in [("fn main(){print(false && (1/0==0))}","false\n"),("fn main(){print(true || (1/0==0))}","true\n"),("fn main(){print(true && false)}","false\n")]{let mut out=vec![];mir::run(&mir::lower(src.as_bytes()).unwrap(),&mut out).unwrap();assert_eq!(out,expected.as_bytes());}}

#[test]fn scalar_calls(){for (src,expected) in [("fn twice(x:Int)->Int{return x*2}\nfn main(){print(twice(3))}","6\n"),("fn choose(x:Bool)->Int{if x{return 1}else{return 2}}\nfn main(){print(choose(false))}","2\n"),("fn show(x:Int){print(x)}\nfn main(){show(7)}","7\n")]{let mut out=vec![];mir::run(&mir::lower(src.as_bytes()).unwrap(),&mut out).unwrap();assert_eq!(out,expected.as_bytes());}}
#[test]fn recursive_depth_limit(){let m=mir::lower(b"fn f(x:Int)->Int{return f(x)}\nfn main(){print(f(1))}").unwrap();assert_eq!(mir::run(&m,vec![]).unwrap_err().code,"RUN004");}
#[test]fn source_span(){let s=b"fn main(){print(1/0)}";let a=aiplus::runtime::run(s,vec![]).unwrap_err();let b=mir::run(&mir::lower(s).unwrap(),vec![]).unwrap_err();assert_eq!((a.code,a.start,a.end),(b.code,b.start,b.end));}

#[test]fn scalar_generic(){let mut out=vec![];mir::run(&mir::lower(b"fn id[T](x:T)->T{return x}\nfn main(){print(id(3));print(id(true))}").unwrap(),&mut out).unwrap();assert_eq!(out,b"3\ntrue\n");}

#[test]fn factorial(){let s=b"fn f(x:Int)->Int{if x==0{return 1}else{return x*f(x-1)}}\nfn main(){print(f(5))}";let mut out=vec![];mir::run(&mir::lower(s).unwrap(),&mut out).unwrap();assert_eq!(out,b"120\n");}
#[test]fn mutual_recursion(){let s=b"fn even(x:Int)->Bool{if x==0{return true}else{return odd(x-1)}}\nfn odd(x:Int)->Bool{if x==0{return false}else{return even(x-1)}}\nfn main(){print(even(8));print(odd(8))}";let mut out=vec![];mir::run(&mir::lower(s).unwrap(),&mut out).unwrap();assert_eq!(out,b"true\nfalse\n");}
#[test]fn invalid_call_target(){let m=Mir{slots:vec![],blocks:vec![Block{instructions:vec![Inst::Invoke(None,1,vec![],(0,0))],term:Some(Term::Return)}]};assert!(mir::verify(&m).is_err());}
#[test]fn invalid_return_type(){let m=Mir{slots:vec![Type::Int],blocks:vec![Block{instructions:vec![Inst::Invoke(Some(0),1,vec![],(0,0))],term:Some(Term::Return)},Block{instructions:vec![],term:Some(Term::Return)}]};assert!(mir::verify(&m).is_err());}
