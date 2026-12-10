#[cfg(not(feature="arena-backend"))] use aiplus::arena_heap::GraphHeap;
#[cfg(feature="arena-backend")] use aiplus::heap::GraphHeap;
#[test]fn repeated_cycles(){for mode in 0..4{let mut h=GraphHeap::new(32);for _ in 0..100{let a=h.alloc_value(vec![],0,1).unwrap();let b=h.alloc_value(vec![a],0,2).unwrap();assert_eq!(h.collect_selected(&[b],mode&1!=0,mode&2!=0),Ok(0));assert_eq!(h.collect_selected(&[],mode&1!=0,mode&2!=0),Ok(2));assert!(!h.contains(a));assert!(!h.contains(b));assert_eq!(h.bytes(),0);}}}
