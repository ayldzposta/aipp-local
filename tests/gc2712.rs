use aiplus::heap::Heap;
#[test]fn profiled_cycle(){let mut h=Heap::new(8);let a=h.alloc(vec![]).unwrap();let b=h.alloc(vec![a]).unwrap();h.set_edges(a,vec![b]).unwrap();assert_eq!(h.collect_profiled(&[a]).unwrap().0,0);assert_eq!(h.collect_profiled(&[]).unwrap().0,2);assert_eq!(h.bytes(),0);}
#[test]fn profiled_invalid_root(){let mut h=Heap::new(8);let a=h.alloc(vec![]).unwrap();h.collect(&[]).unwrap();let b=h.alloc(vec![]).unwrap();assert!(h.collect_profiled(&[a]).is_err());assert!(h.contains(b));assert_eq!(h.collect_profiled(&[]).unwrap().0,1);}
