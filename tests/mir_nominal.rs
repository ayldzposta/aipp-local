use aiplus::{mir,runtime};
fn both(s:&str,expected:&str){let mut a=vec![];let mut b=vec![];runtime::run(s.as_bytes(),&mut a).unwrap();mir::run(&mir::lower(s.as_bytes()).unwrap(),&mut b).unwrap();assert_eq!(a,expected.as_bytes());assert_eq!(a,b);}
#[test]fn record_field(){both("struct Pair{a:Int,b:Bool}\nfn main(){let x=Pair{a:42,b:true};print(x.a);print(x.b)}","42\ntrue\n");}
#[test]fn generic_record(){both("struct Box[T]{value:T}\nfn get[T](x:Box[T])->T{return x.value}\nfn main(){print(get(Box{value:42}));print(get(Box{value:true}))}","42\ntrue\n");}
#[test]fn generic_enum(){both("enum Choice[T]{Yes(T),No}\nfn main(){let a:Choice[Int]=Choice.No;let b=Choice.Yes(1);print(1)}","1\n");}
#[test]fn result_try_ok(){both("fn f()->Result[Int,Bool]{return Ok(7)}\nfn g()->Result[Int,Bool]{let x=f()?;print(x);return Ok(x)}\nfn main(){g()}","7\n");}
#[test]fn result_try_err(){both("fn f()->Result[Int,Bool]{return Err(false)}\nfn g()->Result[Bool,Bool]{let x=f()?;print(x);return Ok(true)}\nfn main(){g();print(3)}","3\n");}
