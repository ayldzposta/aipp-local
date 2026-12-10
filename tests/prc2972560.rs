//! Bounded production root correspondence and independent heap reachability.
use aiplus::{mir, semantic_correspondence as usc, exceptional_machine::TraceStep, heap::GraphHeap};
const LIMIT:usize=20_000_000;
fn fixture()->(mir::Mir,Vec<TraceStep>,Vec<u8>){
 use aiplus::{mir::{Inst,Term,Block,Value},semantic::Type};
 let list=Type::List(Box::new(Type::Int));
 let mut instructions=vec![Inst::Const(0,Value::Int(42)),Inst::List(1,vec![0]),Inst::List(2,vec![1]),Inst::Const(3,Value::Int(0))];
 for _ in 0..260 {instructions.push(Inst::Print(3));}
 instructions.extend([Inst::Index(4,2,3,(0,0)),Inst::Index(5,4,3,(0,0)),Inst::Print(5)]);
 let m=mir::Mir{slots:vec![Type::Int,list.clone(),Type::List(Box::new(list.clone())),Type::Int,list,Type::Int],blocks:vec![Block{instructions,term:Some(Term::Return)}]};
 let mut t=vec![];let mut o=vec![];
 mir::run_exceptional_trace(&m,&mut o,&mut t).unwrap();
 let mut expected="0\n".repeat(260).into_bytes();expected.extend(b"42\n");assert_eq!(o,expected);
 assert!(usc::audit_roots(&m,&t,&o,LIMIT).unwrap().collections>0);
 (m,t,o)
}
fn event(t:&mut [TraceStep])->&mut aiplus::safepoint_audit::Safepoint{
 t.iter_mut().flat_map(|s|s.safepoints.iter_mut()).find(|e|e.graph.iter().any(|(_,edges)|!edges.is_empty())).unwrap()
}
#[test]fn periodic_transitive(){let(_,mut t,_)=fixture();let e=event(&mut t);assert!(!e.pressure);assert!(e.graph.iter().flat_map(|(_,v)|v).all(|h|e.survivors.contains(h)));}
#[test]fn missing_event(){let(m,mut t,o)=fixture();t.iter_mut().find(|s|!s.safepoints.is_empty()).unwrap().safepoints.clear();assert!(usc::audit_roots(&m,&t,&o,LIMIT).is_err());}
#[test]fn missing_survivor(){let(m,mut t,o)=fixture();let e=event(&mut t);let child=e.graph.iter().find_map(|(_,v)|v.first().copied()).unwrap();e.survivors.retain(|h|*h!=child);assert!(usc::audit_roots(&m,&t,&o,LIMIT).is_err());}
#[test]fn coordinated_child_omission(){let(m,mut t,o)=fixture();let e=event(&mut t);let child=e.graph.iter().find_map(|(_,v)|v.first().copied()).unwrap();e.roots.retain(|h|*h!=child);e.survivors.retain(|h|*h!=child);e.graph.retain(|(h,_)|*h!=child);for (_,v) in &mut e.graph{v.retain(|h|*h!=child);}assert!(usc::audit_roots(&m,&t,&o,LIMIT).is_err());}
#[test]fn missing_roots(){let(m,mut t,o)=fixture();let e=event(&mut t);e.roots.clear();e.graph.clear();e.survivors.clear();assert!(usc::audit_roots(&m,&t,&o,LIMIT).is_err());}
#[test]fn wrong_collection_mode(){let(m,mut t,o)=fixture();event(&mut t).pressure=true;assert!(usc::audit_roots(&m,&t,&o,LIMIT).is_err());}
#[test]fn budget_rejection(){let(m,t,o)=fixture();assert!(usc::audit_roots(&m,&t,&o,0).is_err());}
#[test]fn independent_graph_matrix(){
 // Expected closure is computed from integer adjacency, not heap metadata.
 for mask in 0..32usize {let mut h=GraphHeap::new(16);let adj=[vec![],vec![],vec![0],vec![0,1],vec![2,3]];let mut keys=vec![];
 for (i,edges) in adj.iter().enumerate(){let handles=edges.iter().map(|&j|keys[j]).collect();keys.push(h.alloc_value(handles,0,i).unwrap());}
 let mut expected=[false;5];let mut work:Vec<_>=(0..5).filter(|i|mask&(1<<i)!=0).collect();let roots:Vec<_>=work.iter().map(|&i|keys[i]).collect();
 while let Some(i)=work.pop(){if !expected[i]{expected[i]=true;work.extend(adj[i].iter().copied());}}
 assert_eq!(h.collect(&roots).unwrap(),expected.iter().filter(|&&v|!v).count());for i in 0..5{assert_eq!(h.contains(keys[i]),expected[i]);}
 assert_eq!(h.collect(&[]).unwrap(),expected.iter().filter(|&&v|v).count());assert_eq!(h.bytes(),0);
 }
}
