use aiplus::{mir,exceptional_machine::{audit_trace,saturate,TraceStep}};
fn fixture()->(mir::Mir,Vec<TraceStep>){
 let m=mir::lower(b"fn f(){defer{print(1)};print(2)}\nfn main(){defer{f()};print(3)}").unwrap();
 let mut t=vec![];mir::run_exceptional_trace(&m,vec![],&mut t).unwrap();audit_trace(&m,&t,2_000_000).unwrap();(m,t)
}
fn reject(m:&mir::Mir,t:&[TraceStep]){assert_eq!(audit_trace(m,t,2_000_000).unwrap_err().code,"MIR002");}
#[test] fn empty(){let(m,_)=fixture();reject(&m,&[]);}
#[test] fn truncated(){let(m,t)=fixture();for n in 0..t.len(){reject(&m,&t[..n]);}}
#[test] fn reordered(){let(m,t)=fixture();for i in 0..t.len()-1{let mut x=t.clone();x.swap(i,i+1);reject(&m,&x);}}
#[test] fn duplicated(){let(m,t)=fixture();for i in 0..t.len(){let mut x=t.clone();x.insert(i,t[i].clone());reject(&m,&x);}}
#[test] fn forged_depth(){let(m,mut t)=fixture();t[0].depth=2;reject(&m,&t);}
#[test] fn forged_call(){let(m,mut t)=fixture();let i=t.iter().position(|s|s.depth==2).unwrap();t[i].block=0;reject(&m,&t);}
#[test] fn missing_terminal(){let(m,mut t)=fixture();t.last_mut().unwrap().terminal=None;reject(&m,&t);}
#[test] fn resequenced_skip(){let(m,mut t)=fixture();t.remove(1);for(i,s)in t.iter_mut().enumerate(){s.sequence=i;}reject(&m,&t);}
#[test] fn recursive_worklist(){let m=mir::lower(b"fn f(n:Int){if n>0{f(n-1)}}\nfn main(){f(3)}").unwrap();let r=saturate(&m,2_000_000).unwrap();assert!(r.main.returned);assert!(!r.complete);}
