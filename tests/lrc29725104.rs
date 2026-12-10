//! Fixed periodic runtime fixture; retirement is inferred from collector contract.
use aiplus::{mir,heap::Handle,exceptional_machine::PanicState};
#[test]
fn runtime_lifetime_witness(){
 let src=format!("fn main(){{let a=[42];let b=[a];let dead=[99];{}print(b[0][0]);let fresh=[7];print(fresh[0])}}","print(0);".repeat(260));
 let m=mir::lower(src.as_bytes()).unwrap();let mut t=vec![];let mut o=vec![];
 mir::run_exceptional_trace(&m,&mut o,&mut t).unwrap();
 let mut expected="0\n".repeat(260).into_bytes();expected.extend(b"42\n7\n");assert_eq!(o,expected);
 assert_eq!(t.last().unwrap().terminal,Some(PanicState::Finished));
 let mut ids:Vec<Handle>=vec![];let mut rows=String::new();let mut collections=vec![];
 for (i,s) in t.iter().enumerate(){assert_eq!(s.sequence,i);assert!(s.resource_failure.is_none()&&s.allocation_failure.is_none());
 for e in &s.safepoints{collections.push(i);assert!(!e.pressure&&e.temporary.is_empty());let norm=|hs:&[Handle]|{let mut v:Vec<_>=hs.iter().map(|h|ids.iter().position(|x|x==h).unwrap()).collect();v.sort_unstable();v};
 let roots=norm(&e.roots);let survivors=norm(&e.survivors);let mut graph:Vec<_>=e.graph.iter().map(|(h,es)|(ids.iter().position(|x|x==h).unwrap(),norm(es))).collect();graph.sort();
 assert_eq!(roots,vec![1]);assert_eq!(survivors,vec![0,1]);assert_eq!(graph,vec![(0,vec![]),(1,vec![0])]);rows.push_str("C 1 0 1\n");}
 for a in &s.allocations{assert!(!a.pressure&&!ids.contains(&a.handle));let edges:Vec<_>=a.edges.iter().map(|h|ids.iter().position(|x|x==h).unwrap()).collect();let n=ids.len();assert_eq!(edges,if n==1{vec![0]}else{vec![]});ids.push(a.handle);rows.push_str(&format!("A {} {}\n",n,if edges.is_empty(){"-"}else{"0"}));}
 }
 assert_eq!(collections,vec![255,511]);
 assert_eq!(rows,"A 0 -\nA 1 0\nA 2 -\nC 1 0 1\nC 1 0 1\nA 3 -\n");
 if let Some(p)=std::env::var_os("LRC_WITNESS_PATH"){std::fs::write(p,rows).unwrap();}
}
