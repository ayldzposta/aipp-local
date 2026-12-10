use aiplus::{mir,runtime,resource::FileHandle};
fn both(s:&str,want:&[u8]){let mut a=vec![];let mut b=vec![];runtime::run(s.as_bytes(),&mut a).unwrap();mir::run(&mir::lower(s.as_bytes()).unwrap(),&mut b).unwrap();assert_eq!(a,want);assert_eq!(a,b);}
#[test]fn loop_join(){both("fn main(){let keep=[42];var i=0;while i<1000{if i<500{let x=[i]}else{let y=[i]};i+=1};print(keep[0])}",b"42\n");}
#[test]fn cleanup_order(){both("fn main(){let a=[42];defer{print(a[0])};defer{print(7)}}",b"7\n42\n");}
#[test]fn orphan_cleanup_end(){let mut m=mir::lower(b"fn main(){}").unwrap();m.blocks[0].term=Some(mir::Term::CleanupEnd);assert!(mir::verify(&m).is_err());}
#[test]fn unbalanced_cleanup(){let mut m=mir::lower(b"fn main(){defer{print(1)}}").unwrap();for b in &mut m.blocks{b.instructions.retain(|i|!matches!(i,mir::Inst::RunCleanup(_)));}assert!(mir::verify(&m).is_err());}
#[test]fn alias_drop(){let p=std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"),"/Cargo.toml"));let a=FileHandle::open_read(p).unwrap();let b=a.clone();drop(a);assert!(!b.is_closed());b.close();assert!(b.is_closed());}
#[test]fn quota_reuse(){let p=std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"),"/Cargo.toml"));let mut files=vec![];for _ in 0..64{files.push(FileHandle::open_read(p).unwrap());}assert!(FileHandle::open_read(p).is_err());files[0].close();assert!(FileHandle::open_read(p).is_ok());}
