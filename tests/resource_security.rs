use aiplus::resource::{FileHandle,with_read_root};
use std::path::Path;
#[test]fn default_deny(){assert!(FileHandle::open_language(Path::new("Cargo.toml")).is_err());}
#[test]fn grant_restored(){with_read_root(Path::new("."),||assert!(FileHandle::open_language(Path::new("Cargo.toml")).is_ok())).unwrap();default_deny();}
#[test]fn traversal(){with_read_root(Path::new("."),||assert!(FileHandle::open_language(Path::new("../Cargo.toml")).is_err())).unwrap();}
#[test]fn absolute(){with_read_root(Path::new("."),||assert!(FileHandle::open_language(Path::new(concat!(env!("CARGO_MANIFEST_DIR"),"/Cargo.toml"))).is_err())).unwrap();}
#[test]fn directory(){with_read_root(Path::new("."),||assert!(FileHandle::open_language(Path::new("src")).is_err())).unwrap();}
#[test]fn quota_alias(){with_read_root(Path::new("."),||{let hs=(0..64).map(|_|FileHandle::open_language(Path::new("Cargo.toml")).unwrap()).collect::<Vec<_>>();let alias=hs[0].clone();assert!(FileHandle::open_language(Path::new("Cargo.toml")).is_err());alias.close();alias.close();assert!(hs[0].is_closed());assert!(FileHandle::open_language(Path::new("Cargo.toml")).is_ok());}).unwrap();}
#[cfg(unix)]#[test]fn symlink(){let root=std::env::temp_dir().join(format!("aipp-security-{}",std::process::id()));std::fs::create_dir(&root).unwrap();std::os::unix::fs::symlink(concat!(env!("CARGO_MANIFEST_DIR"),"/Cargo.toml"),root.join("link")).unwrap();with_read_root(&root,||assert!(FileHandle::open_language(Path::new("link")).is_err())).unwrap();std::fs::remove_dir_all(root).unwrap();}
#[test]fn both_default_deny(){let s=br#"fn f()->Result[Bool,String]{let h=file_open("Cargo.toml")?;print(false);return Ok(true)}
fn main(){f();print(true)}"#;let mut a=vec![];let mut b=vec![];aiplus::runtime::run(s,&mut a).unwrap();aiplus::mir::run(&aiplus::mir::lower(s).unwrap(),&mut b).unwrap();assert_eq!(a,b"true\n");assert_eq!(a,b);}
