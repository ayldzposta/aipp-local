use aiplus::{mir,semantic_correspondence as usc,exceptional_machine::TraceStep};
const LIMIT:usize=20_000_000;
fn trace(src:&str)->(mir::Mir,Vec<TraceStep>,Vec<u8>){let m=mir::lower(src.as_bytes()).unwrap();let mut t=vec![];let mut o=vec![];mir::run_exceptional_trace(&m,&mut o,&mut t).unwrap();(m,t,o)}
const SIMPLE:&str="fn main(){let a=[42];print(a[0])}";
#[test]fn integrated(){let(m,t,o)=trace(SIMPLE);usc::audit_roots(&m,&t,&o,LIMIT).unwrap();}
#[test]fn omission(){let(m,mut t,o)=trace(SIMPLE);usc::audit_roots(&m,&t,&o,LIMIT).unwrap();let s=t.iter_mut().find(|s|matches!(m.blocks[s.block].instructions.get(s.instruction),Some(mir::Inst::Index(..)))&&s.terminal.is_none()).unwrap();s.frame_handles.last_mut().unwrap().clear();s.frame_roots.last_mut().unwrap().clear();s.managed_slots.clear();assert!(usc::audit_roots(&m,&t,&o,LIMIT).is_err());}
#[test]fn identity(){let(m,mut t,o)=trace("fn main(){let a=[42];let b=[43];print(a[0]);print(b[0])}");usc::audit_roots(&m,&t,&o,LIMIT).unwrap();let hs:Vec<_>=t.iter().flat_map(|s|s.allocations.iter().map(|a|a.handle)).collect();let s=t.iter_mut().find(|s|s.frame_handles.iter().flatten().any(|x|x.1==hs[0])&&s.frame_handles.iter().flatten().any(|x|x.1==hs[1])).unwrap();s.frame_handles.iter_mut().flatten().find(|x|x.1==hs[0]).unwrap().1=hs[1];assert!(usc::audit_roots(&m,&t,&o,LIMIT).is_err());}
#[test]fn managed_return(){let(m,t,o)=trace("fn f(a:List[Int])->List[Int]{defer{print(1)};return a}\nfn main(){let a=[42];let b=f(a);print(b[0])}");usc::audit_roots(&m,&t,&o,LIMIT).unwrap();}
#[test]fn scalar(){let(m,t,o)=trace("fn main(){let a=42;print(a)}");usc::audit_roots(&m,&t,&o,LIMIT).unwrap();}
#[test]fn budget(){let(m,t,o)=trace(SIMPLE);let r=usc::audit_roots(&m,&t,&o,LIMIT).unwrap();let used=LIMIT-r.remaining_budget;assert!(matches!(usc::audit_roots(&m,&t,&o,used-1),Err(usc::Failure::BudgetExceeded(_))));}
