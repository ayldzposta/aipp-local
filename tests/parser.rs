use aiplus::parser::parse;
#[test] fn valid(){for s in ["fn main() { print(\"hi\") }","struct P {\nx: Int\ny: Int\n}\nfn main(){let p=P{x:1,y:2}}","enum E { A, B(Int) }","fn f[T](x:T)->T{return x}","fn main(){if true {return} else {return}}","fn main(){while true {defer {print(1)}}}","fn main(){for x in 1..3 {print(x)}}","import std.core","impl P {fn f(self){return}}"]{assert!(parse(s.as_bytes()).is_ok(),"{s}");}}
#[test] fn invalid(){for s in ["fn main(){","struct P{x:Int y:Int}","enum E{}","fn f(x){}","fn main(){let x=}","fn main(){a < b < c}","fn main(){let x=1 let y=2}","fn main(){let x=P{}}"]{assert!(parse(s.as_bytes()).is_err(),"{s}");}}
#[test] fn precedence(){let a=parse(b"fn main(){1+2*3}").unwrap();let e=&a.children[0].children.last().unwrap().children[0];assert_eq!(e.children[1].text,"+");assert_eq!(e.children[2].children[1].text,"*");}
#[test] fn right_assoc(){let a=parse(b"fn main(){a??b??c}").unwrap();let e=&a.children[0].children.last().unwrap().children[0];assert_eq!(e.children[2].kind,"binary");}
#[test] fn syntax_not_types(){assert!(parse(b"fn main(){let x:Int=\"a\"}").is_ok());}
#[test] fn nesting_limit(){let s=format!("fn main(){{ {}1{} }}","(".repeat(200),")".repeat(200));assert!(parse(s.as_bytes()).is_err());}
