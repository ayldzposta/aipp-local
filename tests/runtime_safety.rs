use aiplus::{mir,runtime};
fn both(s:&str,w:&str){let mut a=vec![];let mut b=vec![];runtime::run(s.as_bytes(),&mut a).unwrap();mir::run(&mir::lower(s.as_bytes()).unwrap(),&mut b).unwrap();assert_eq!(a,w.as_bytes());assert_eq!(a,b);}
#[test] fn replace_unicode(){both("fn main(){print(replace(\"éaé\",\"é\",\"x\"))}","xax\n");}
#[test] fn replace_empty(){both("fn main(){print(replace(\"ab\",\"\",\"-\"))}","-a-b-\n");}
#[test] fn convert_int(){both("fn main(){print(to_string(42))}","42\n");}
#[test] fn convert_bool(){both("fn main(){print(to_string(true))}","true\n");}
#[test] fn convert_text(){both("fn main(){print(to_string(\"abc\"))}","abc\n");}
#[test] fn math_abs(){both("fn main(){print(abs(0-42))}","42\n");}
#[test] fn math_min(){both("fn main(){print(min(3,2))}","2\n");}
#[test] fn math_max(){both("fn main(){print(max(3,2))}","3\n");}
#[test] fn list_length(){both("fn main(){print(length([1,2]))}","2\n");}
#[test] fn list_len(){both("fn main(){print(len([1,2]))}","2\n");}
#[test] fn list_push(){both("fn main(){let xs=[1];print(length(push(xs,2)));print(length(xs))}","2\n1\n");}
#[test] fn list_pop(){both("fn main(){let xs=[1,2];print(length(pop(xs)));print(length(xs))}","1\n2\n");}
#[test] fn list_nested(){both("fn main(){let xs=[[1]];let ys=push(xs,[2]);print(ys[1][0])}","2\n");}
#[test] fn bad_builtin(){let mut m=mir::lower(b"fn main(){let x=1;print(x)}").unwrap();m.blocks[0].instructions.push(mir::Inst::Builtin(0,"replace".into(),vec![0],(0,0)));assert!(mir::verify(&m).is_err());}
#[cfg(target_os="linux")] #[test] fn hard_link_denied(){let d=std::env::temp_dir().join(format!("aipp-hardlink-{}",std::process::id()));std::fs::create_dir(&d).unwrap();std::fs::write(d.join("a"),"x").unwrap();std::fs::hard_link(d.join("a"),d.join("b")).unwrap();aiplus::resource::with_read_root(&d,||{assert!(aiplus::resource::FileHandle::open_language(std::path::Path::new("b")).is_err());}).unwrap();std::fs::remove_dir_all(d).unwrap();}
