use aiplus::{resource::{FileHandle,with_read_limits},mir,runtime};
#[cfg(not(feature="arena-backend"))]
use aiplus::arena_heap::{GraphHeap,ReclaimMode};
#[cfg(feature="arena-backend")]
use aiplus::heap::{GraphHeap,ReclaimMode};
use std::{path::Path,cell::Cell,rc::Rc};
struct Probe(Rc<Cell<usize>>,bool);
impl Drop for Probe {fn drop(&mut self){self.0.set(self.0.get()+1);if self.1{panic!("RSC destructor panic")}}}
#[test]fn payload_exactly_once(){let count=Rc::new(Cell::new(0));let mut h=GraphHeap::new(4);let a=h.alloc_value(vec![],0,Probe(count.clone(),true)).unwrap();let b=h.alloc_value(vec![],0,Probe(count.clone(),false)).unwrap();let c=h.alloc_value(vec![],0,Probe(count.clone(),false)).unwrap();assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||h.collect_ablation(&[c],ReclaimMode::PanicSafe))).is_err());assert_eq!(count.get(),2);assert!(!h.contains(a)&&!h.contains(b)&&h.contains(c));assert_eq!(h.collect_ablation(&[],ReclaimMode::PanicSafe),Ok(1));assert_eq!(h.bytes(),0);drop(h);assert_eq!(count.get(),3);}
#[test]fn double_panic_subprocess(){const KEY:&str="AIPLUS_RSC_DOUBLE_PANIC";if std::env::var_os(KEY).is_some(){let c=Rc::new(Cell::new(0));let mut h=GraphHeap::new(2);for _ in 0..2{h.alloc_value(vec![],0,Probe(c.clone(),true)).unwrap();}let _=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||h.collect_ablation(&[],ReclaimMode::PanicSafe)));std::process::exit(42);}let output=std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact","double_panic_subprocess","--nocapture"]).env(KEY,"1").current_dir(std::env::temp_dir()).output().unwrap();#[cfg(unix)]{use std::os::unix::process::ExitStatusExt;assert_eq!(output.status.signal(),Some(6));}#[cfg(not(unix))]assert!(!output.status.success()&&output.status.code()!=Some(42));assert_eq!(String::from_utf8_lossy(&output.stderr).matches("RSC destructor panic").count(),2);}
#[test]fn shared_quota_and_accounting(){with_read_limits(Path::new("."),2,1024,||{let a=FileHandle::open_language(Path::new("Cargo.toml")).unwrap();let b=a.clone();let c=FileHandle::open_language(Path::new("Cargo.toml")).unwrap();assert_eq!(FileHandle::open_count(),2);let one=FileHandle::shared_state_bytes(&[a.clone()]);assert!(one>0);assert_eq!(FileHandle::shared_state_bytes(&[a.clone(),b.clone(),c.clone()]),2*one);assert!(!a.aliases(&c));b.close();assert_eq!(FileHandle::open_count(),1);assert!(a.is_closed());drop(c);assert_eq!(FileHandle::open_count(),0);}).unwrap();}
fn both(s:&[u8],expected:&[u8],panic:bool){with_read_limits(Path::new("."),1,1024,||{let mut a=vec![];let mut b=vec![];let x=runtime::run(s,&mut a);assert_eq!(FileHandle::open_count(),0);let y=mir::run(&mir::lower(s).unwrap(),&mut b);assert_eq!(FileHandle::open_count(),0);assert_eq!(x.is_err(),panic);assert_eq!(x.err().map(|e|e.code),y.err().map(|e|e.code));assert_eq!(a,expected);assert_eq!(a,b);}).unwrap();}
#[test]fn interprocedural_aggregate_alias(){both(br#"fn identity(h:File)->File{return h}
fn close(xs:List[File]){file_close(xs[0])}
fn f()->Result[Bool,String]{let h=file_open("Cargo.toml")?;let a=identity(h);close([a]);print(file_closed(h));return Ok(true)}
fn main(){f()}"#,b"true\n",false);}
#[test]fn panic_resource_cleanup(){both(br#"fn f()->Result[Bool,String]{let h=file_open("Cargo.toml")?;defer{print(file_closed(h))};defer{file_close(h)};panic("x");return Ok(true)}
fn main(){f()}"#,b"true\n",true);}
#[test]fn result_resource_cleanup(){both(br#"fn f()->Result[Bool,String]{let h=file_open("Cargo.toml")?;defer{print(file_closed(h))};defer{file_close(h)};let x=file_open("missing-aipp-file")?;return Ok(true)}
fn main(){f()}"#,b"true\n",false);}
