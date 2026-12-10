use aiplus::{runtime::run,semantic::check};
#[test] fn identity(){let mut out=vec![];run(b"fn id[T](x:T)->T{return x}\nfn main(){print(id(42));print(id(\"AI++\"))}",&mut out).unwrap();assert_eq!(out,b"42\nAI++\n");}
#[test] fn list(){let mut out=vec![];run(b"fn first[T](xs:List[T])->T{return xs[0]}\nfn main(){print(first([42]))}",&mut out).unwrap();assert_eq!(out,b"42\n");}
#[test] fn mismatch(){assert_eq!(check(b"fn f[T](x:T,y:T)->T{return x}\nfn main(){f(1,true)}").unwrap_err().code,"SEM003");}
#[test] fn unsupported_operation(){assert_eq!(check(b"fn f[T](x:T)->T{return x+x}").unwrap_err().code,"SEM003");}
