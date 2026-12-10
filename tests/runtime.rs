use aiplus::runtime::run;
fn output(s:&str)->String{let mut out=vec![];run(s.as_bytes(),&mut out).unwrap();String::from_utf8(out).unwrap()}
#[test] fn hello(){assert_eq!(output("fn main(){print(\"Hello, AI++!\")}"),"Hello, AI++!\n");}
#[test] fn arithmetic(){assert_eq!(output("fn main(){print(1+2*3)}"),"7\n");}
#[test] fn function(){assert_eq!(output("fn f(x:Int)->Int{return x*2}\nfn main(){print(f(3))}"),"6\n");}
#[test] fn loops(){assert_eq!(output("fn main(){var s=0;for x in 1..=3{s+=x};while s<8{s+=1};print(s)}"),"8\n");}
#[test] fn list(){assert_eq!(output("fn main(){let xs=[1,2];print(xs[1])}"),"2\n");}
#[test] fn short_circuit(){assert_eq!(output("fn main(){print(false && (1/0==0))}"),"false\n");}
#[test] fn cleanup(){assert_eq!(output("fn main(){defer{print(1)};defer{print(2)};print(3)}"),"3\n2\n1\n");}
#[test] fn panic_cleanup(){let mut out=vec![];let e=run(b"fn main(){defer{print(1)};print(1/0)}",&mut out).unwrap_err();assert_eq!(e.code,"RUN002");assert_eq!(out,b"1\n");}
#[test] fn limits(){assert_eq!(run(b"fn main(){while true{}}",vec![]).unwrap_err().code,"RUN004");}
#[test] fn float32_supported(){assert_eq!(output("fn main(){let x:Float32=1.5;print(x)}"),"1.5\n");}
#[test] fn bounds(){assert_eq!(run(b"fn main(){let xs=[1];print(xs[2])}",vec![]).unwrap_err().code,"RUN002");}
#[test]fn double_panic_stops_outer_cleanup(){let mut out=vec![];let e=run(b"fn f(){defer{print(2)};defer{panic(\"second\")};panic(\"first\")}\nfn main(){defer{print(1)};f()}",&mut out).unwrap_err();assert_eq!(e.code,"RUN006");assert!(out.is_empty());}
