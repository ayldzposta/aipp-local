use aiplus::resource::FileHandle;
#[test]fn alias_close(){let h=FileHandle::open_read(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"),"/Cargo.toml"))).unwrap();let alias=h.clone();let mut b=[0;1];assert_eq!(h.read(&mut b).unwrap(),1);alias.close();assert!(h.is_closed());h.close();assert_eq!(alias.read(&mut b).unwrap_err().kind(),std::io::ErrorKind::BrokenPipe);}
