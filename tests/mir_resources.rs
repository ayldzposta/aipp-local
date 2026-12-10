use aiplus::{mir,runtime};
fn both(s:&str,expected:&str,fail:bool){let mut a=vec![];let mut b=vec![];let (x,y)=aiplus::resource::with_read_root(std::path::Path::new("."),||(runtime::run(s.as_bytes(),&mut a),mir::run(&mir::lower(s.as_bytes()).unwrap(),&mut b))).unwrap();assert_eq!(a,expected.as_bytes());assert_eq!(a,b);if fail{let x=x.unwrap_err();let y=y.unwrap_err();assert_eq!((x.code,x.start,x.end,x.message),(y.code,y.start,y.end,y.message));}else{x.unwrap();y.unwrap();}}
#[test]fn text_utf8(){both(r#"fn main(){print("merhaba dünya\nAI++")}"#,"merhaba dünya\nAI++\n",false);}
#[test]fn file_alias(){both(r#"fn f()->Result[Bool,String]{let h=file_open("Cargo.toml")?;let a=h;file_close(a);file_close(h);print(file_closed(h));return Ok(true)}
fn main(){f()}"#,"true\n",false);}
#[test]fn file_closed_read(){both(r#"fn f()->Result[Bool,String]{let h=file_open("Cargo.toml")?;file_close(h);let s=file_read(h)?;print(s);return Ok(true)}
fn main(){f();print(42)}"#,"42\n",false);}
#[test]fn file_defer(){both(r#"fn f()->Result[Bool,String]{let h=file_open("Cargo.toml")?;defer{print(file_closed(h))};defer{file_close(h)};return Ok(true)}
fn main(){f()}"#,"true\n",false);}
#[test]fn file_panic(){both(r#"fn f()->Result[Bool,String]{let h=file_open("Cargo.toml")?;defer{print(file_closed(h))};defer{file_close(h)};panic("x");return Ok(true)}
fn main(){f()}"#,"true\n",true);}
#[test]fn file_missing(){both(r#"fn f()->Result[Bool,String]{let h=file_open("/nonexistent/aiplus-test-file")?;print(false);return Ok(true)}
fn main(){f();print(true)}"#,"true\n",false);}
#[test]fn file_gc(){both(r#"fn f()->Result[Bool,String]{let h=file_open("Cargo.toml")?;let xs=[h];var i=0;while i<5500{let x=[[i]];i+=1};file_close(xs[0]);print(file_closed(h));return Ok(true)}
fn main(){f()}"#,"true\n",false);}
#[test]fn invalid_file_close(){let mut m=mir::lower(b"fn main(){let x=1;print(x)}").unwrap();m.blocks[0].instructions.push(mir::Inst::FileClose(0));assert_eq!(mir::verify(&m).unwrap_err().code,"MIR002");}
#[test]fn linked_mir(){let root=std::env::temp_dir().join(format!("aiplus-mir-link-{}",std::process::id()));std::fs::create_dir(&root).unwrap();let p=root.join("main.aipp");std::fs::write(&p,"import util\nfn main(){let x:util.Box[Int]=util.Box{value:42};print(x.value)}").unwrap();std::fs::write(root.join("util.aipp"),"struct Box[T]{value:T}").unwrap();let linked=aiplus::linking::link(&root,&p).unwrap();let mut out=vec![];mir::run(&mir::lower_ast(linked.ast).unwrap(),&mut out).unwrap();assert_eq!(out,b"42\n");std::fs::remove_dir_all(root).unwrap();}
