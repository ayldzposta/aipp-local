use aiplus::{parser::parse,semantic::{typed_ir,Type}};
#[test]fn concrete_body(){let p=typed_ir(parse(b"fn id[T](x:T)->T{return x}\nfn main(){id(1);id(true)}").unwrap()).unwrap();assert_eq!(p.specializations.len(),2);assert_eq!(p.specializations[0].body.children[0].children[0].ty,Some(Type::Int));assert_eq!(p.specializations[1].body.children[0].children[0].ty,Some(Type::Bool));}
