//! Independent fixture expectations; production sources remain frozen.
use aiplus::{mir::{self,Inst}, exceptional_machine::TraceStep, heap::Handle, safepoint_audit::Safepoint, semantic_correspondence as sc};
use std::collections::{HashMap,HashSet};
const LIMIT:usize=20_000_000;
fn closure(graph:&HashMap<Handle,Vec<Handle>>,roots:&HashSet<Handle>)->Option<HashSet<Handle>>{
 let mut seen=roots.clone(); loop {let mut next=seen.clone();for h in &seen{next.extend(graph.get(h)?.iter().copied());}if next==seen{return Some(seen)}seen=next;}
}
fn authenticate(e:&Safepoint, roots:&HashSet<Handle>,graph:&HashMap<Handle,Vec<Handle>>,pressure:bool)->bool{
 let Some(keep)=closure(graph,roots) else{return false};let observed:HashMap<_,_>=e.graph.iter().cloned().collect();
 e.pressure==pressure && e.roots.iter().copied().collect::<HashSet<_>>()==*roots && e.survivors.iter().copied().collect::<HashSet<_>>()==keep && e.survivors.len()==keep.len() && observed.len()==e.graph.len() && observed.len()==keep.len() && keep.iter().all(|h|observed.get(h)==graph.get(h))
}
fn run(src:&str)->(mir::Mir,Vec<TraceStep>,Vec<u8>){let m=mir::lower(src.as_bytes()).unwrap();let mut t=vec![];let mut o=vec![];mir::run_exceptional_trace(&m,&mut o,&mut t).unwrap();(m,t,o)}
fn fixture()->(mir::Mir,Vec<TraceStep>,Vec<u8>){
 let src=format!("fn main(){{let a=[42];let b=[a];let dead=[99];{}print(b[0][0])}}", "print(0);".repeat(260));
 let (m,t,o)=run(&src);let mut expected="0\n".repeat(260).into_bytes();expected.extend(b"42\n");assert_eq!(o,expected);(m,t,o)
}
fn event(t:&[TraceStep])->&Safepoint{t.iter().flat_map(|s|&s.safepoints).next().unwrap()}
fn event_mut(t:&mut [TraceStep])->&mut Safepoint{t.iter_mut().flat_map(|s|&mut s.safepoints).next().unwrap()}
fn expected(t:&[TraceStep])->(HashSet<Handle>,HashMap<Handle,Vec<Handle>>,Handle){let h:Vec<_>=t.iter().flat_map(|s|&s.allocations).map(|a|a.handle).collect();assert_eq!(h.len(),3);assert_eq!(h.iter().copied().collect::<HashSet<_>>().len(),3);(HashSet::from([h[1]]),HashMap::from([(h[0],vec![]),(h[1],vec![h[0]]),(h[2],vec![])]),h[2])}
#[test]fn exact_roots_and_transitive(){let(m,t,o)=fixture();let(r,g,_)=expected(&t);assert!(authenticate(event(&t),&r,&g,false));assert!(event(&t).temporary.is_empty());sc::audit_roots(&m,&t,&o,LIMIT).unwrap();}
#[test]fn missing_root(){let(_,mut t,_)=fixture();let(r,g,_)=expected(&t);event_mut(&mut t).roots.clear();assert!(!authenticate(event(&t),&r,&g,false));}
#[test]fn spurious_root(){let(_,mut t,_)=fixture();let(r,g,h)=expected(&t);let e=event_mut(&mut t);e.roots.push(h);e.survivors.push(h);e.graph.push((h,vec![]));assert!(!authenticate(e,&r,&g,false));}
#[test]fn coordinated_edge_omission(){let(_,mut t,_)=fixture();let(r,g,_)=expected(&t);let e=event_mut(&mut t);let top=*r.iter().next().unwrap();e.graph.retain(|(h,_)|*h==top);e.graph[0].1.clear();e.survivors=vec![top];assert!(!authenticate(e,&r,&g,false));}
#[test]fn mode_mutation(){let(_,mut t,_)=fixture();let(r,g,_)=expected(&t);event_mut(&mut t).pressure=true;assert!(!authenticate(event(&t),&r,&g,false));}
#[test]fn unreachable_handle_substitution(){let(_,mut t,_)=fixture();let(r,g,h)=expected(&t);let e=event_mut(&mut t);e.roots=vec![h];assert!(!authenticate(e,&r,&g,false));}
#[test]fn frame_and_payload(){let(m,t,o)=run("fn f(a:List[Int])->List[Int]{defer{print(1)};return a}\nfn main(){let a=[42];let b=f(a);print(b[0])}");assert_eq!(o,b"1\n42\n");assert!(t.iter().any(|s|s.depth>1&&!s.payload_values.is_empty()));sc::tac_check(&m,&t,&o,LIMIT).unwrap();let mut bad=t.clone();bad.iter_mut().find(|s|!s.payload_values.is_empty()).unwrap().payload_values.clear();assert!(sc::tac_check(&m,&bad,&o,LIMIT).is_err());}
#[test]fn exceptional_cleanup(){let m=mir::lower(b"fn f()->String{defer{panic(\"x\")};return \"value\"}\nfn main(){print(f())}").unwrap();let mut t=vec![];let mut o=vec![];assert!(mir::run_exceptional_trace(&m,&mut o,&mut t).is_err());assert!(t.iter().any(|s|!s.payload_values.is_empty()));sc::tac_check(&m,&t,&o,LIMIT).unwrap();let mut bad=t.clone();bad.iter_mut().find(|s|!s.resume_ids.iter().all(Vec::is_empty)).unwrap().resume_ids.clear();assert!(sc::tac_check(&m,&bad,&o,LIMIT).is_err());}
#[test]fn file_fallback_no_periodic(){let src=format!("fn f()->Result[Bool,String]{{let h=file_open(\"Cargo.toml\")?;defer{{file_close(h)}};{}return Ok(true)}}\nfn main(){{f()}}","print(0);".repeat(260));let(m,t,o)=aiplus::resource::with_read_root(std::path::Path::new("."),||run(&src)).unwrap();assert!(m.blocks.iter().flat_map(|b|&b.instructions).any(|i|matches!(i,Inst::FileOpen(..))));assert_eq!(o,"0\n".repeat(260).as_bytes());assert!(t.len()>256);assert!(t.iter().flat_map(|s|&s.safepoints).all(|e|e.pressure));}
