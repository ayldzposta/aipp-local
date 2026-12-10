//! Closed drain reference model and bounded production observations.
use aiplus::{mir,cleanup_audit,exceptional_machine::TraceStep};
const LIMIT:usize=20_000_000;
fn drain(mut pending:Vec<usize>)->Vec<usize>{let mut done=vec![];while let Some(i)=pending.pop(){done.push(i);}done}
#[test]fn finite_drain(){for n in 0..128{assert_eq!(drain((0..n).collect()),(0..n).rev().collect::<Vec<_>>());}}
#[test]fn empty_terminal(){assert!(drain(vec![]).is_empty());}
fn run(src:&str)->(mir::Mir,Vec<TraceStep>,Vec<u8>,Option<&'static str>){let m=mir::lower(src.as_bytes()).unwrap();let mut t=vec![];let mut o=vec![];let e=mir::run_exceptional_trace(&m,&mut o,&mut t).err().map(|e|e.code);(m,t,o,e)}
const NESTED:&str="fn f(){defer{print(2)};panic(\"x\")}\nfn main(){defer{print(1)};f()}";
#[test]fn nested_drain(){let(m,t,o,e)=run(NESTED);assert_eq!(e,Some("RUN006"));assert_eq!(o,b"2\n1\n");let l=cleanup_audit::audit(&m,&t,LIMIT).unwrap();assert_eq!(l.instances.len(),2);cleanup_audit::validate_terminal(&l,&mut {LIMIT}).unwrap();}
#[test]fn abort_terminal(){let(m,t,o,e)=run("fn main(){defer{print(1)};defer{panic(\"y\")};panic(\"x\")}");assert_eq!(e,Some("RUN006"));assert!(o.is_empty());let l=cleanup_audit::audit(&m,&t,LIMIT).unwrap();cleanup_audit::validate_terminal(&l,&mut {LIMIT}).unwrap();}
#[test]fn truncated_trace(){let(m,mut t,o,_)=run(NESTED);assert!(aiplus::semantic_correspondence::tac_check(&m,&t,&o,LIMIT).is_ok());t.pop();assert!(aiplus::semantic_correspondence::tac_check(&m,&t,&o,LIMIT).is_err());}
