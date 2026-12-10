use aiplus::heap::{Heap,HeapError};
#[test] fn rooted_cycle(){let mut h=Heap::new(10);let a=h.alloc(vec![]).unwrap();let b=h.alloc(vec![a]).unwrap();h.set_edges(a,vec![b]).unwrap();assert_eq!(h.collect(&[a]),Ok(0));assert_eq!(h.collect(&[]),Ok(2));assert_eq!(h.live(),0);}
#[test] fn stale_root(){let mut h=Heap::new(10);let a=h.alloc(vec![]).unwrap();h.collect(&[]).unwrap();let b=h.alloc(vec![]).unwrap();assert_ne!(a,b);assert_eq!(h.collect(&[a]),Err(HeapError::InvalidHandle));assert!(h.contains(b));}
#[test] fn limit(){let mut h=Heap::new(1);h.alloc(vec![]).unwrap();assert_eq!(h.alloc(vec![]),Err(HeapError::Limit));}
#[test] fn reuse_capacity(){let mut h=Heap::new(1);for _ in 0..100{h.alloc(vec![]).unwrap();assert_eq!(h.collect(&[]),Ok(1));}}
#[test] fn foreign_handle(){let mut a=Heap::new(2);let mut b=Heap::new(2);let x=a.alloc(vec![]).unwrap();b.alloc(vec![]).unwrap();assert_eq!(b.collect(&[x]),Err(HeapError::InvalidHandle));}
