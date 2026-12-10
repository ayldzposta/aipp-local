use aiplus::{runtime,semantic};
fn run(s:&str)->Vec<u8>{let mut out=vec![];aiplus::resource::with_read_root(std::path::Path::new("."),||runtime::run(s.as_bytes(),&mut out)).unwrap().unwrap();out}
#[test]fn read_and_alias(){assert_eq!(run(r#"import std.io
fn f()->Result[Bool,String]{let h=file_open("Cargo.toml")?;let alias=h;let s=file_read(h)?;assert(contains(s,"aiplus"));file_close(alias);file_close(h);print(file_closed(h));return Ok(true)}
fn main(){f()}"#),b"true\n");}
#[test]fn closed_error(){assert_eq!(run(r#"fn f()->Result[Bool,String]{let h=file_open("Cargo.toml")?;file_close(h);let s=file_read(h)?;print(s);return Ok(true)}
fn main(){f();print(42)}"#),b"42\n");}
#[test]fn defer_alias(){assert_eq!(run(r#"fn close(h:File){defer{file_close(h)}}
fn f()->Result[Bool,String]{let h=file_open("Cargo.toml")?;close(h);print(file_closed(h));return Ok(true)}
fn main(){f()}"#),b"true\n");}
#[test]fn panic_cleanup(){let mut out=vec![];let e=aiplus::resource::with_read_root(std::path::Path::new("."),||runtime::run(br#"fn f()->Result[Bool,String]{let h=file_open("Cargo.toml")?;defer{print(file_closed(h))};defer{file_close(h)};panic("x");return Ok(true)}
fn main(){f()}"#,&mut out)).unwrap().unwrap_err();assert_eq!(e.code,"RUN006");assert_eq!(out,b"true\n");}
#[test]fn wrong_handle(){assert!(semantic::check(b"fn main(){file_close(1)}").is_err());}
#[test]fn gc_alias(){assert_eq!(run(r#"fn f()->Result[Bool,String]{let h=file_open("Cargo.toml")?;let xs=[h];var i=0;while i<5500{let x=[[i]];i+=1};file_close(xs[0]);print(file_closed(h));return Ok(true)}
fn main(){f()}"#),b"true\n");}
#[test]fn result_cleanup(){assert_eq!(run(r#"fn fail(h:File)->Result[Bool,String]{defer{file_close(h)};return Err("failure")}
fn f()->Result[Bool,String]{let h=file_open("Cargo.toml")?;fail(h);print(file_closed(h));return Ok(true)}
fn main(){f()}"#),b"true\n");}
#[test]fn missing_file(){assert_eq!(run(r#"fn f()->Result[Bool,String]{let h=file_open("/nonexistent/aiplus-test-file")?;print(false);return Ok(true)}
fn main(){f();print(true)}"#),b"true\n");}
