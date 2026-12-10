use aiplus::mir;
#[test]fn lazy_scan(){let m=mir::lower(b"fn main(){var i=0;while i<4000{let x=[i];i+=1};print(i)}").unwrap();let mut out=vec![];let p=mir::profile(&m,&mut out).unwrap();assert_eq!(out,b"4000\n");assert_eq!(p.allocations,4000);assert!(p.root_scans<=250);assert_eq!(p.root_scans,p.collections);}
#[test]fn lazy_cleanup(){let m=mir::lower(b"fn main(){let keep=[[42]];defer{print(keep[0][0])};var i=0;while i<4000{let x=[i];i+=1}} ").unwrap();let mut out=vec![];let p=mir::profile(&m,&mut out).unwrap();assert_eq!(out,b"42\n");assert_eq!(p.root_scans,p.collections);}
