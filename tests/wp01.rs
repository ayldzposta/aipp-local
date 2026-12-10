use aiplus::mir;
#[test]fn cleanup_profile(){let m=mir::lower(b"fn main(){let keep=[42];defer{print(keep[0])};var i=0;while i<1000{let x=[i];i+=1}}").unwrap();let mut out=vec![];let p=mir::profile(&m,&mut out).unwrap();assert_eq!(out,b"42\n");assert!(p.precise&&p.allocations>=1000&&p.collections>0&&p.peak_bytes>0);}
#[test]fn panic_cleanup(){let m=mir::lower(b"fn fail(){panic(\"bad\")};fn main(){let keep=[42];defer{print(keep[0])};fail()}").unwrap();let mut out=vec![];assert!(mir::run(&m,&mut out).is_err());assert_eq!(out,b"42\n");}
