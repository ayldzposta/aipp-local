use aiplus::{mir,heap_provenance,exceptional_machine::TraceStep};
fn traced()->(mir::Mir,Vec<TraceStep>){let m=mir::lower(b"fn main(){let keep=[[42]];var i=0;while i<300{let x=[i];i+=1};print(keep[0][0])}").unwrap();let mut t=vec![];mir::run_exceptional_trace(&m,vec![],&mut t).unwrap();(m,t)}
fn valid(m:&mir::Mir,t:&[TraceStep])->bool{heap_provenance::audit(m,t,20_000_000).is_ok()}
#[test]fn provenance_positive(){let(m,t)=traced();let r=heap_provenance::audit(&m,&t,20_000_000).unwrap();assert!(r.allocations>300&&r.collections>0&&r.reclaimed>0);}
#[test]fn all_events_removed(){let(m,mut t)=traced();assert!(valid(&m,&t));for s in &mut t{s.safepoints.clear();}assert!(!valid(&m,&t));}
#[test]fn duplicated_event(){let(m,mut t)=traced();assert!(valid(&m,&t));let s=t.iter_mut().find(|s|!s.safepoints.is_empty()).unwrap();s.safepoints.push(s.safepoints[0].clone());assert!(!valid(&m,&t));}
#[test]fn moved_event(){let(m,mut t)=traced();assert!(valid(&m,&t));let i=t.iter().position(|s|!s.safepoints.is_empty()).unwrap();let e=t[i].safepoints.remove(0);t[i-1].safepoints.push(e);assert!(!valid(&m,&t));}
#[test]fn stale_allocation(){let(m,mut t)=traced();assert!(valid(&m,&t));let h=t.iter().flat_map(|s|&s.allocations).next().unwrap().handle;let s=t.iter_mut().rev().find(|s|!s.allocations.is_empty()).unwrap();s.allocations[0].handle=h;assert!(!valid(&m,&t));}
#[test]fn missing_allocation(){let(m,mut t)=traced();assert!(valid(&m,&t));t.iter_mut().find(|s|!s.allocations.is_empty()).unwrap().allocations.clear();assert!(!valid(&m,&t));}
#[test]fn graph_edge_and_survivor(){let(m,mut t)=traced();assert!(valid(&m,&t));let e=t.iter_mut().flat_map(|s|&mut s.safepoints).find(|e|e.graph.iter().any(|(_,edges)|!edges.is_empty())).unwrap();let h=e.graph.iter_mut().find(|(_,edges)|!edges.is_empty()).unwrap().1.pop().unwrap();e.graph.retain(|(x,_)|*x!=h);e.survivors.retain(|x|*x!=h);e.roots.retain(|x|*x!=h);assert!(!valid(&m,&t));}
#[test]fn allocation_edge_forgery(){let(m,mut t)=traced();assert!(valid(&m,&t));t.iter_mut().flat_map(|s|&mut s.allocations).find(|a|!a.edges.is_empty()).unwrap().edges.clear();assert!(!valid(&m,&t));}
