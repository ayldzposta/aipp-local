use aiplus::{runtime::run,semantic::check};
fn output(s:&str)->String{let mut out=vec![];run(s.as_bytes(),&mut out).unwrap();String::from_utf8(out).unwrap()}
#[test]fn inferred_record(){assert_eq!(output("struct Box[T]{value:T}\nfn main(){let a=Box{value:42};let b=Box{value:true};print(a.value);print(b.value)}"),"42\ntrue\n");}
#[test]fn contextual_record(){assert_eq!(output("struct Box[T]{value:T}\nfn main(){let a:Box[Byte]=Box{value:42};print(a.value)}"),"42\n");}
#[test]fn nested_generic_function(){assert_eq!(output("struct Box[T]{value:T}\nfn get[T](x:Box[T])->T{return x.value}\nfn main(){print(get(Box{value:42}))}"),"42\n");}
#[test]fn mismatch(){assert_eq!(check(b"struct Box[T]{value:T}\nfn main(){let a:Box[Int]=Box{value:true}}").unwrap_err().code,"SEM003");}
#[test]fn repeated_parameter(){assert_eq!(check(b"struct Pair[T]{a:T,b:T}\nfn main(){let x=Pair{a:1,b:true}}").unwrap_err().code,"SEM003");}
#[test]fn enum_context(){assert!(check(b"enum Choice[T]{Yes(T),No}\nfn main(){let a:Choice[Int]=Choice.No;let b:Choice[Int]=Choice.Yes(1)}").is_ok());assert_eq!(output("enum Choice[T]{Yes(T),No}\nfn main(){let a:Choice[Int]=Choice.No;let b=Choice.Yes(1);print(1)}"),"1\n");}
#[test]fn enum_missing_context(){assert_eq!(check(b"enum Choice[T]{Yes(T),No}\nfn main(){let a=Choice.No}").unwrap_err().code,"SEM005");}
#[test]fn enum_mismatch(){assert_eq!(check(b"enum Choice[T]{Yes(T),No}\nfn main(){let a:Choice[Int]=Choice.Yes(true)}").unwrap_err().code,"SEM003");}
#[test]fn concrete_layouts(){use aiplus::semantic::{aggregate_layouts,Type};let ls=aggregate_layouts(b"struct Box[T]{value:T}\nfn main(){let a=Box{value:1};let b=Box{value:true}}").unwrap();assert_eq!(ls.len(),2);assert!(ls.iter().any(|l|l.members==vec![("value".into(),vec![Type::Int])]));assert!(ls.iter().any(|l|l.members==vec![("value".into(),vec![Type::Bool])]));}
