use aiplus::runtime::run;
fn output(s:&str)->String{let mut out=vec![];run(s.as_bytes(),&mut out).unwrap();String::from_utf8(out).unwrap()}
#[test] fn some(){assert_eq!(output("fn main(){let x:Int?=Some(7);print(x??9)}"),"7\n");}
#[test] fn result_ok(){assert_eq!(output("fn f()->Result[Int,String]{return Ok(7)}\nfn g()->Result[Int,String]{let x=f()?;print(x);return Ok(x)}\nfn main(){g()}"),"7\n");}
#[test] fn result_err_cleanup(){assert_eq!(output("fn f()->Result[Int,String]{return Err(\"bad\")}\nfn g()->Result[Int,String]{defer{print(2)};let x=f()?;print(x);return Ok(x)}\nfn main(){g();print(3)}"),"2\n3\n");}
#[test] fn wrong_error_type(){assert!(aiplus::semantic::check(b"fn f()->Result[Int,String]{return Err(\"bad\")}\nfn g()->Result[Int,Int]{let x=f()?;return Ok(x)}").is_err());}
#[test] fn no_context(){assert!(aiplus::semantic::check(b"fn main(){let x=Some(1)}").is_err());}
