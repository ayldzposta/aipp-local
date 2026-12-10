use aiplus::mir::{lower,PreparedMir};
#[test] fn scalar_equivalence(){let m=lower(b"fn main(){var i=0;while i<4000{i+=1};print(i)}").unwrap();let p=PreparedMir::new(&m).unwrap();assert!(p.is_scalar());let(mut a,mut b)=(Vec::new(),Vec::new());p.run(&mut a).unwrap();p.run_general(&mut b).unwrap();assert_eq!(a,b);assert_eq!(a,b"4000\n");}
#[test] fn managed_fallback(){let m=lower(b"fn main(){let x=[42];defer{print(x[0])}}").unwrap();let p=PreparedMir::new(&m).unwrap();assert!(!p.is_scalar());let mut a=Vec::new();p.run(&mut a).unwrap();assert_eq!(a,b"42\n");}
#[test] fn reject_invalid(){assert!(PreparedMir::new(&Default::default()).is_err());}
#[test] fn repeated(){let m=lower(b"fn main(){print(42)}").unwrap();let p=PreparedMir::new(&m).unwrap();for _ in 0..10{let mut a=Vec::new();p.run(&mut a).unwrap();assert_eq!(a,b"42\n");}}
