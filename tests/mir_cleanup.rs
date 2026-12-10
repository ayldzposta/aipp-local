use aiplus::{mir,runtime};
fn both(s:&str,expected:&str){let mut a=vec![];let mut b=vec![];runtime::run(s.as_bytes(),&mut a).unwrap();mir::run(&mir::lower(s.as_bytes()).unwrap(),&mut b).unwrap();assert_eq!(a,expected.as_bytes());assert_eq!(a,b);}
#[test]fn defer_lifo(){both("fn main(){defer{print(1)};defer{print(2)};print(3)}","3\n2\n1\n");}
#[test]fn defer_scope(){both("fn main(){if true{defer{print(2)};print(1)};print(3)}","1\n2\n3\n");}
#[test]fn defer_return(){both("fn f()->Int{var x=7;defer{x=9;print(x)};return x}\nfn main(){print(f())}","9\n7\n");}
#[test]fn defer_result(){both("fn f()->Result[Int,Bool]{return Err(false)}\nfn g()->Result[Int,Bool]{defer{print(2)};let x=f()?;print(x);return Ok(x)}\nfn main(){g();print(3)}","2\n3\n");}
#[test]fn defer_loop(){both("fn main(){var i=0;while i<3{defer{print(i)};i+=1}}","1\n2\n3\n");}
#[test]fn defer_capture(){both("fn main(){var x=1;defer{print(x)};x=8}","8\n");}
#[test]fn mir_gc_pressure(){both("fn main(){let keep=[[42]];var i=0;while i<5500{let x=[[i]];i+=1};print(keep[0][0])}","42\n");}

#[test]fn invalid_record_layout(){let mut m=mir::lower(b"struct Pair{a:Int,b:Bool}\nfn main(){let x=Pair{a:42,b:true};print(x.a)}").unwrap();for b in &mut m.blocks{for i in &mut b.instructions{if let mir::Inst::Record(_,fields)=i{fields.pop();}}}assert_eq!(mir::verify(&m).unwrap_err().code,"MIR002");}
#[test]fn invalid_field_layout(){let mut m=mir::lower(b"struct Pair{a:Int}\nfn main(){let x=Pair{a:42};print(x.a)}").unwrap();for b in &mut m.blocks{for i in &mut b.instructions{if let mir::Inst::Field(_,_,name)=i{*name="missing".into();}}}assert_eq!(mir::verify(&m).unwrap_err().code,"MIR002");}
#[test]fn invalid_enum_layout(){let mut m=mir::lower(b"enum Choice[T]{Yes(T),No}\nfn main(){let x=Choice.Yes(1);print(1)}").unwrap();for b in &mut m.blocks{for i in &mut b.instructions{if let mir::Inst::Enum(_,name,_)=i{*name="missing".into();}}}assert_eq!(mir::verify(&m).unwrap_err().code,"MIR002");}
