use aiplus::{mir,resource_analysis::analyze,resource::{FileHandle,with_read_limits}};
use std::path::Path;
#[test]fn call_and_aggregate(){let m=mir::lower(br#"fn identity(h:File)->File{return h}
fn close(xs:List[File]){file_close(xs[0])}
fn f()->Result[Bool,String]{let h=file_open("Cargo.toml")?;let a=identity(h);close([a]);let s=file_read(h);return Ok(true)}
fn main(){f()}"#).unwrap();let r=analyze(&m).unwrap();assert_eq!(r.closes.len(),1);assert_eq!(r.reads.len(),1);assert_eq!(r.closes[0].possible_sites.len(),1);assert_eq!(r.closes[0].possible_sites,r.reads[0].possible_sites);assert!(!r.complete);}
#[test]fn branch_union(){let m=mir::lower(br#"fn f(b:Bool)->Result[Bool,String]{let a=file_open("Cargo.toml")?;let c=file_open("Cargo.lock")?;var h=a;if b{h=c};file_close(h);return Ok(true)}
fn main(){f(true)}"#).unwrap();let r=analyze(&m).unwrap();assert_eq!(r.closes[0].possible_sites.len(),2);}
#[test]fn recursive_summary(){let m=mir::lower(br#"fn identity(h:File,n:Int)->File{if n==0{return h};return identity(h,n-1)}
fn f()->Result[Bool,String]{let h=file_open("Cargo.toml")?;file_close(identity(h,2));return Ok(true)}
fn main(){f()}"#).unwrap();let r=analyze(&m).unwrap();assert_eq!(r.closes[0].possible_sites.len(),1);}
#[test]fn invalid_mir(){assert!(analyze(&mir::Mir::default()).is_err());}
#[test]fn shared_lifetime(){with_read_limits(Path::new("."),2,1024,||{let before=FileHandle::live_shared_bytes();let a=FileHandle::open_language(Path::new("Cargo.toml")).unwrap();let one=FileHandle::live_shared_bytes();assert!(one>before);let b=a.clone();assert_eq!(FileHandle::live_shared_bytes(),one);b.close();assert_eq!(FileHandle::live_shared_bytes(),one);drop(a);assert_eq!(FileHandle::live_shared_bytes(),one);drop(b);assert_eq!(FileHandle::live_shared_bytes(),before);}).unwrap();}
