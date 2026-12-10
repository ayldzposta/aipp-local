use aiplus::mir;
#[test]fn scalar_no_gc(){let m=mir::lower(b"fn main(){var i=0;while i<4000{i+=1};print(i)}").unwrap();let mut out=vec![];let p=mir::profile(&m,&mut out).unwrap();assert_eq!(out,b"4000\n");assert_eq!((p.collections,p.root_scans,p.allocations),(0,0,0));}
#[test]fn modes_agree(){let m=mir::lower(b"fn main(){let keep=[42];defer{print(keep[0])};var i=0;while i<1000{let x=[i];i+=1}}").unwrap();let(mut a,mut b)=(vec![],vec![]);mir::run(&m,&mut a).unwrap();mir::profile(&m,&mut b).unwrap();assert_eq!(a,b);assert_eq!(a,b"42\n");}
