#[cfg(not(feature="arena-backend"))]
use aiplus::arena_heap::GraphHeap;
#[cfg(feature="arena-backend")]
use aiplus::heap::GraphHeap;
#[test] fn detailed_batch_patterns(){for mask in 0..256u32{for batch in [false,true]{let mut h=GraphHeap::new(8);let keys:Vec<_>=(0..8).map(|i|h.alloc_value(vec![],i,i).unwrap()).collect();let roots:Vec<_>=(0..8).filter(|i|mask&(1<<i)!=0).map(|i|keys[i]).collect();assert_eq!(h.collect_detailed(&roots,batch).unwrap().0,8-roots.len());for i in 0..8{assert_eq!(h.contains(keys[i]),mask&(1<<i)!=0);}for _ in 0..8-roots.len(){assert!(!keys.contains(&h.alloc_value(vec![],0,99).unwrap()));}assert_eq!(h.collect(&[]),Ok(8));assert_eq!(h.bytes(),0);}}}
