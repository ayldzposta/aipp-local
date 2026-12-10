use aiplus::{mir,flow_resource,resource::{self,FileHandle}};
use std::path::Path;
#[test]fn overwrite(){let m=mir::lower(br#"fn f()->Result[Bool,String]{let a=file_open("Cargo.toml")?;let b=file_open("Cargo.lock")?;var h=a;h=b;file_close(h);return Ok(true)}
fn main(){f()}"#).unwrap();let r=flow_resource::analyze(&m).unwrap();assert_eq!(r.closes.len(),1);assert_eq!(r.closes[0].sites.len(),1);assert!(!r.complete);}
#[test]fn join(){let m=mir::lower(br#"fn f(b:Bool)->Result[Bool,String]{let a=file_open("Cargo.toml")?;let c=file_open("Cargo.lock")?;var h=a;if b{h=c};file_close(h);return Ok(true)}
fn main(){f(true)}"#).unwrap();assert_eq!(flow_resource::analyze(&m).unwrap().closes[0].sites.len(),2);}
#[test]fn invalid(){assert!(flow_resource::analyze(&mir::Mir::default()).is_err());}
#[test]fn scoped_budget(){resource::with_read_root(Path::new("."),||{resource::with_shared_budget(0,||assert!(FileHandle::open_language(Path::new("Cargo.toml")).is_err())).unwrap();resource::with_shared_budget(1024,||{let h=FileHandle::open_language(Path::new("Cargo.toml")).unwrap();let n=resource::scoped_shared_bytes();assert!(n>0);let a=h.clone();assert_eq!(resource::scoped_shared_bytes(),n);a.close();drop(h);assert_eq!(resource::scoped_shared_bytes(),n);drop(a);assert_eq!(resource::scoped_shared_bytes(),0);}).unwrap();}).unwrap();}
#[test]fn local_state(){let m=mir::lower(br#"fn f()->Result[Bool,String]{let a=file_open("Cargo.toml")?;let b=a;file_close(b);let x=file_read(a);return Ok(true)}
fn main(){f()}"#).unwrap();let r=flow_resource::analyze(&m).unwrap();assert_eq!(r.closes[0].state,flow_resource::State::Open);assert_eq!(r.reads[0].state,flow_resource::State::Unknown);}
