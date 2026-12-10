use aiplus::{mir,exceptional_machine::{audit_trace,saturate,saturate_reference,PanicState,TraceStep}};
fn fixture()->(mir::Mir,Vec<TraceStep>){let m=mir::lower(b"fn f(){defer{print(1)};print(2)}\nfn main(){defer{f()};print(3)}").unwrap();let mut t=vec![];mir::run_exceptional_trace(&m,vec![],&mut t).unwrap();(m,t)}
fn renumber(t:&mut [TraceStep]){for(i,s)in t.iter_mut().enumerate(){s.sequence=i;}}
#[test] fn resequenced_reorder(){let(m,t)=fixture();for i in 0..t.len()-1{let mut x=t.clone();x.swap(i,i+1);renumber(&mut x);assert!(audit_trace(&m,&x,2_000_000).is_err());}}
#[test] fn resequenced_duplicate(){let(m,t)=fixture();for i in 0..t.len(){let mut x=t.clone();x.insert(i,t[i].clone());renumber(&mut x);assert!(audit_trace(&m,&x,2_000_000).is_err());}}
#[test] fn terminal_forgery(){let(m,mut t)=fixture();t.last_mut().unwrap().terminal=Some(PanicState::Aborted);assert!(audit_trace(&m,&t,2_000_000).is_err());}
#[test] fn reference_oracle(){for src in ["fn main(){print(1)}","fn f(n:Int){if n>0{f(n-1)}}\nfn main(){f(3)}","fn f(){panic(\"x\")}\nfn main(){defer{f()};panic(\"x\")}"]{let m=mir::lower(src.as_bytes()).unwrap();assert_eq!(saturate(&m,2_000_000).unwrap().summaries,saturate_reference(&m,2_000_000).unwrap().summaries);}}
#[test] fn explicit_terminal(){let(m,t)=fixture();assert_eq!(t.last().unwrap().terminal,Some(PanicState::Finished));audit_trace(&m,&t,2_000_000).unwrap();}
