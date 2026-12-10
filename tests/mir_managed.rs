use aiplus::{mir::{self,Mir,Block,Inst,Term,Value},semantic::Type};
fn both(s:&str,expected:&str){let mut a=vec![];let mut b=vec![];aiplus::runtime::run(s.as_bytes(),&mut a).unwrap();mir::run(&mir::lower(s.as_bytes()).unwrap(),&mut b).unwrap();assert_eq!(a,expected.as_bytes());assert_eq!(a,b);}
#[test]fn list(){both("fn main(){let xs=[1,2,3];print(xs[1])}","2\n");}
#[test]fn nested(){both("fn main(){let xs=[[1],[2]];print(xs[1][0])}","2\n");}
#[test]fn generic_list(){both("fn first[T](xs:List[T])->T{return xs[0]}\nfn main(){print(first([7]));print(first([true]))}","7\ntrue\n");}
#[test]fn optional(){both("fn main(){let x:Int?=Some(7);let y:Int?=none;print(x??(1/0));print(y??9)}","7\n9\n");}
#[test]fn result_construction(){both("fn f()->Result[Int,Bool]{return Ok(7)}\nfn g()->Result[Int,Bool]{return Err(false)}\nfn main(){f();g();print(1)}","1\n");}
#[test]fn bounds(){let s=b"fn main(){let x=[1];print(x[2])}";let a=aiplus::runtime::run(s,vec![]).unwrap_err();let b=mir::run(&mir::lower(s).unwrap(),vec![]).unwrap_err();assert_eq!((a.code,a.start,a.end),(b.code,b.start,b.end));}
#[test]fn invalid_list(){let m=Mir{slots:vec![Type::Bool,Type::List(Box::new(Type::Int))],blocks:vec![Block{instructions:vec![Inst::Const(0,Value::Bool(true)),Inst::List(1,vec![0])],term:Some(Term::Return)}]};assert!(mir::verify(&m).is_err());}
#[test]fn invalid_wrap(){let m=Mir{slots:vec![Type::Int,Type::Optional(Box::new(Type::Bool))],blocks:vec![Block{instructions:vec![Inst::Const(0,Value::Int(1)),Inst::Wrap(1,"Some".into(),Some(0))],term:Some(Term::Return)}]};assert!(mir::verify(&m).is_err());}
