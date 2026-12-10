use aiplus::{lex,Kind};
fn texts(s:&str)->Vec<String>{lex(s.as_bytes()).unwrap().into_iter().map(|t|t.text).collect()}
#[test] fn longest(){assert_eq!(texts("1..=2 3.4d 5d -6 ?? != ->"),["1","..=","2","3.4d","5d","-","6","??","!=","->",""]);}
#[test] fn numeric_kinds(){let t=lex(b"1 2.3 4d 5.6d").unwrap();assert_eq!(t.iter().map(|t|t.kind).collect::<Vec<_>>(),[Kind::Int,Kind::Float,Kind::Dec,Kind::Dec,Kind::Eof]);}
#[test] fn keywords(){assert_eq!(lex(b"fn Fn _x").unwrap().iter().map(|t|t.kind).collect::<Vec<_>>(),[Kind::Keyword,Kind::Id,Kind::Id,Kind::Eof]);}
#[test] fn crlf(){assert_eq!(texts("let x=1\r\nlet y=2"),texts("let x=1\nlet y=2"));}
#[test] fn comments(){assert_eq!(texts("x // hi\n y"),["x",";","y",""]);}
#[test] fn continuation(){assert_eq!(texts("x +\n y\n .z"),["x","+","y",".","z",""]);}
#[test] fn grouping(){assert_eq!(texts("f(1,\n2)\n[3,\n4]"),["f","(","1",",","2",")",";","[","3",",","4","]",""]);}
#[test] fn block(){assert_eq!(texts("if x\n{\ny\n}\nelse {z}"),["if","x","{",";","y",";","}","else","{","z","}",""]);}
#[test] fn explicit(){assert_eq!(texts("x;\n;y"),["x",";","y",""]);}
#[test] fn unicode(){let t=lex("\"Türkçe\"".as_bytes()).unwrap();assert_eq!(t[0].end,10);assert_eq!(t[0].kind,Kind::String);}
#[test] fn invalid_utf8(){assert_eq!(lex(&[255]).unwrap_err().code,"LEX001");}
#[test] fn bad_string(){assert_eq!(lex(b"\"abc").unwrap_err().code,"LEX002");}
#[test] fn bad_escape(){assert_eq!(lex(b"\"\\q\"").unwrap_err().code,"LEX003");}
#[test] fn unicode_id(){assert_eq!(lex("ş".as_bytes()).unwrap_err().code,"LEX004");}
#[test] fn empty(){assert_eq!(texts("\n// hi\n"),[""]);}
