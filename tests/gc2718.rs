#[cfg(not(feature="arena-backend"))]
use aiplus::arena_heap::GraphHeap;
#[cfg(feature="arena-backend")]
use aiplus::heap::GraphHeap;
#[test] fn mortality_patterns(){for mask in 0..256u32{let mut h=GraphHeap::new(8);let keys:Vec<_>=(0..8).map(|i|h.alloc_value(vec![],i,i).unwrap()).collect();let roots:Vec<_>=(0..8).filter(|i|mask&(1<<i)!=0).map(|i|keys[i]).collect();assert_eq!(h.collect_mortality(&roots),Ok(8-roots.len()));for i in 0..8{assert_eq!(h.contains(keys[i]),mask&(1<<i)!=0);}for _ in 0..8-roots.len(){assert!(!keys.contains(&h.alloc_value(vec![],0,99).unwrap()));}assert_eq!(h.collect_mortality(&[]),Ok(8));assert_eq!(h.bytes(),0);}}
#[test] fn transitive_and_threshold(){for n in [1,24,31,32,33,128]{let mut h=GraphHeap::new(n);let mut keys=Vec::new();for i in 0..n{keys.push(h.alloc_value(keys.last().copied().into_iter().collect(),i,i).unwrap());}let bytes=h.bytes();assert_eq!(h.collect_mortality(&[keys[n-1]]),Ok(0));assert_eq!(h.bytes(),bytes);assert_eq!(h.collect_mortality(&[]),Ok(n));assert_eq!(h.bytes(),0);}}
