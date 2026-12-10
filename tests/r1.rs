use aiplus::runtime::run;
fn output(s:&str)->String{let mut out=vec![];run(s.as_bytes(),&mut out).unwrap();String::from_utf8(out).unwrap()}
#[test] fn record(){assert_eq!(output("struct P{x:Int}\nfn main(){let p=P{x:7};print(p.x)}"),"7\n");}
#[test] fn record_parameter(){assert_eq!(output("struct P{x:Int}\nfn f(p:P)->Int{return p.x}\nfn main(){print(f(P{x:8}))}"),"8\n");}
#[test] fn enum_values(){assert_eq!(output("enum E{A,B(Int)}\nfn main(){let a=E.A;let b=E.B(1);print(1)}"),"1\n");}
#[test] fn optional_none(){assert_eq!(output("fn main(){let x:String?=none;print(x??\"default\")}"),"default\n");}
#[test] fn missing_field(){assert_eq!(run(b"struct P{x:Int,y:Int}\nfn main(){let p=P{x:1}}",vec![]).unwrap_err().code,"SEM007");}
