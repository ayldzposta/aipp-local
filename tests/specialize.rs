use aiplus::semantic::{specializations,Type};
#[test]fn dedup(){let p=specializations(b"fn id[T](x:T)->T{return x}\nfn main(){id(1);id(2);id(true)}").unwrap();assert_eq!(p.len(),2);assert_eq!(p[0].args,vec![Type::Int]);}
#[test]fn nested(){let p=specializations(b"fn id[T](x:T)->T{return x}\nfn wrap[T](x:T)->T{return id(x)}\nfn main(){wrap(1)}").unwrap();assert_eq!(p.len(),2);}
#[test]fn growth(){assert_eq!(specializations(b"fn grow[T](x:T){grow([x])}\nfn main(){grow(1)}").unwrap_err().code,"GEN001");}
