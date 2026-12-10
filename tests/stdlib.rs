use aiplus::{runtime,semantic};
fn run(s:&str)->String{let mut out=Vec::new();runtime::run(s.as_bytes(),&mut out).unwrap();String::from_utf8(out).unwrap()}
#[test] fn example(){assert_eq!(run(include_str!("../examples/stdlib.aipp")),"42\n2\n1\n3\nAI++\n");}
#[test] fn math(){assert_eq!(run("fn main() { print(min(2, 3)); print(max(2, 3)) }"),"2\n3\n");}
#[test] fn strings(){assert_eq!(run("fn main() { print(replace(\"aba\", \"a\", \"x\")); println(to_string(42)) }"),"xbx\n42\n");}
#[test] fn lists(){assert_eq!(run("fn main() { let xs = [1, 2]; print(length(pop(xs))); print(length(xs)) }"),"1\n2\n");}
#[test] fn bad_types(){for s in ["fn main() { abs(true) }","fn main() { min(1) }","fn main() { push([1], true) }","fn main() { read_line() }"]{assert!(semantic::check(s.as_bytes()).is_err(),"{s}");}}
#[test] fn assertion(){assert_eq!(runtime::run(b"fn main() { assert(false) }",Vec::new()).unwrap_err().code,"RUN006");}
#[test] fn panic(){assert_eq!(runtime::run(b"fn main() { panic(\"bad\") }",Vec::new()).unwrap_err().code,"RUN006");}
