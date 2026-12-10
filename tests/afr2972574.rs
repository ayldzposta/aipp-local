//! Scoped heap fixtures: explicit collection, not an independent runtime root extractor.
use aiplus::heap::{GraphHeap,Handle,HeapError};
use std::collections::{HashMap,HashSet};
fn base()->usize { let mut h=GraphHeap::new(1); h.alloc_value(vec![],0,0u32).unwrap(); h.bytes() }
fn closure(g:&HashMap<Handle,Vec<Handle>>, roots:&[Handle])->HashSet<Handle>{
 let mut seen:HashSet<_>=roots.iter().copied().collect();
 loop {let mut next=seen.clone(); for h in &seen {next.extend(g[h].iter().copied());} if next==seen{return seen} seen=next;}
}
fn fixture(mask:usize){
 let b=base(); let mut h=GraphHeap::new(4);
 let a=h.alloc_value(vec![],3,11u32).unwrap();
 let edges=vec![a,a]; let charge=b+7+edges.capacity()*std::mem::size_of::<Handle>();
 let c=h.alloc_value(edges,7,22).unwrap(); let d=h.alloc_value(vec![],5,33).unwrap();
 let ids=[a,c,d]; let values=[11,22,33]; let charges=[b+3,charge,b+5];
 let graph=HashMap::from([(a,vec![]),(c,vec![a,a]),(d,vec![])]);
 let roots:Vec<_>=(0..3).filter(|i|mask&(1<<i)!=0).map(|i|ids[i]).collect();
 let keep=closure(&graph,&roots); assert_eq!(h.collect(&roots).unwrap(),3-keep.len());
 let expected:usize=(0..3).filter(|i|keep.contains(&ids[*i])).map(|i|charges[i]).sum();
 assert_eq!(h.bytes(),expected);
 assert_eq!(h.alloc_value(roots.clone(),usize::MAX,44),Err(HeapError::Limit));
 assert_eq!((h.live(),h.bytes()),(keep.len(),expected));
 for i in 0..3 {assert_eq!(h.get_value(ids[i]),if keep.contains(&ids[i]){Some(&values[i])}else{None});}
 assert_eq!(h.collect(&roots).unwrap(),0); assert_eq!(h.bytes(),expected);
}
#[test]fn explicit_collection_matrix(){for mask in 0..8{fixture(mask)}}
#[test]fn pressure_object_limit(){let mut h=GraphHeap::new(2);let a=h.alloc_value(vec![],0,1u32).unwrap();let b=h.alloc_value(vec![a,a],0,2).unwrap();let bytes=h.bytes();assert!(!h.fits(&vec![b],0));assert_eq!(h.collect(&[b]).unwrap(),0);assert_eq!(h.alloc_value(vec![b],0,3),Err(HeapError::Limit));assert_eq!((h.live(),h.bytes()),(2,bytes));assert_eq!(h.get_value(a),Some(&1));assert_eq!(h.get_value(b),Some(&2));}
#[test]fn byte_limit_after_reclaim(){let b=base();let mut h=GraphHeap::with_budget(4,2*b);let a=h.alloc_value(vec![],0,1u32).unwrap();let d=h.alloc_value(vec![],0,2).unwrap();assert!(!h.fits(&vec![],b+1));assert_eq!(h.collect(&[a]).unwrap(),1);assert_eq!(h.alloc_value(vec![],b+1,3),Err(HeapError::Limit));assert_eq!((h.live(),h.bytes()),(1,b));assert!(!h.contains(d));assert_eq!(h.get_value(a),Some(&1));}
#[test]fn stale_edge_rejection(){let mut h=GraphHeap::new(2);let a=h.alloc_value(vec![],0,1u32).unwrap();h.collect(&[]).unwrap();assert_eq!(h.alloc_value(vec![a],0,2),Err(HeapError::InvalidHandle));assert_eq!((h.live(),h.bytes()),(0,0));}
#[test]fn repeat_rejection_then_success(){let mut h=GraphHeap::new(1);let a=h.alloc_value(vec![],0,1u32).unwrap();let b=h.bytes();for _ in 0..128{assert_eq!(h.alloc_value(vec![],0,2),Err(HeapError::Limit));assert_eq!((h.live(),h.bytes()),(1,b));}h.collect(&[]).unwrap();let c=h.alloc_value(vec![],0,3).unwrap();assert_ne!(a,c);assert_eq!(h.get_value(c),Some(&3));}
#[test]fn zero_capacity(){let mut h=GraphHeap::new(0);assert_eq!(h.alloc_value(vec![],0,1u32),Err(HeapError::Limit));assert_eq!((h.live(),h.bytes()),(0,0));}
#[test]fn portable_units(){for p in 0..64u64{for e in 0..32u64{assert_eq!(aiplus::resource_accounting::pac_units(p,e).unwrap(),1+p+e);}}assert!(aiplus::resource_accounting::pac_units(u64::MAX,0).is_err());assert!(aiplus::resource_accounting::pac_units(0,u64::MAX).is_err());}
fn authenticate(expected:&[(usize,Handle)], observed:&[(usize,Handle)])->bool{expected==observed}
#[test]fn coordinated_alias_mutation(){let mut h=GraphHeap::new(2);let a=h.alloc_value(vec![],0,1u32).unwrap();let b=h.alloc_value(vec![],0,2).unwrap();let expected=[(0,a),(1,a),(2,b)];assert!(authenticate(&expected,&expected));assert!(!authenticate(&expected,&[(0,b),(1,b),(2,a)]));assert!(!authenticate(&expected,&[(0,a),(2,b)]));assert!(!authenticate(&expected,&[(0,a),(1,a),(1,b)]));}
