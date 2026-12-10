use aiplus::heap::{Heap,HeapError};
#[test] fn oversized(){let mut h=Heap::with_budget(10,128);assert_eq!(h.alloc_sized(vec![],129),Err(HeapError::Limit));assert_eq!(h.bytes(),0);}
#[test] fn reclaim(){let mut h=Heap::with_budget(10,1024);let a=h.alloc_sized(vec![],100).unwrap();let n=h.bytes();assert!(n>=100);h.collect(&[a]).unwrap();assert_eq!(h.bytes(),n);h.collect(&[]).unwrap();assert_eq!(h.bytes(),0);}
#[test] fn edge_update_atomic(){let mut h=Heap::with_budget(10,1024);let a=h.alloc(vec![]).unwrap();let n=h.bytes();assert_eq!(h.set_edges(a,vec![a;1024]),Err(HeapError::Limit));assert_eq!(h.bytes(),n);}
#[test] fn pressure(){let mut h=Heap::with_budget(10,1024);for _ in 0..1000{h.alloc_sized(vec![],500).unwrap();h.collect(&[]).unwrap();assert_eq!(h.bytes(),0);}}
#[test] fn overflow(){let mut h=Heap::with_budget(10,usize::MAX);assert_eq!(h.alloc_sized(vec![],usize::MAX),Err(HeapError::Limit));}
#[test] fn live_edges(){let mut h=Heap::with_budget(10,1024);let a=h.alloc_sized(vec![],100).unwrap();let b=h.alloc_sized(vec![a],100).unwrap();let n=h.bytes();h.collect(&[b]).unwrap();assert_eq!(h.bytes(),n);assert!(h.contains(a));}
