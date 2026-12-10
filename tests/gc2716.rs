#[cfg(feature="arena-backend")] use aiplus::heap::GraphHeap;
#[cfg(not(feature="arena-backend"))] use aiplus::arena_heap::GraphHeap;
use std::{cell::Cell,rc::Rc};
#[test] fn all_small_survival_patterns(){
 for mask in 0..256u32 {let mut h=GraphHeap::new(8);let k:Vec<_>=(0..8).map(|i|h.alloc_value(vec![],i,i).unwrap()).collect();let roots:Vec<_>=(0..8).filter(|i|mask&(1<<i)!=0).map(|i|k[i]).collect();assert_eq!(h.collect(&roots),Ok(8-roots.len()));for i in 0..8{assert_eq!(h.get_value(k[i]).copied(),if mask&(1<<i)!=0{Some(i)}else{None});}let new:Vec<_>=(0..8-roots.len()).map(|_|h.alloc_value(vec![],0,99).unwrap()).collect();for x in new{assert!(!k.contains(&x));}assert_eq!(h.collect(&[]),Ok(8));assert_eq!(h.bytes(),0);}
}
#[test] fn threshold_and_profile_equivalence(){for n in [0,1,24,31,32,33,128]{let mut h=GraphHeap::new(128);let k:Vec<_>=(0..n).map(|i|h.alloc_value(vec![],i,i).unwrap()).collect();let roots:Vec<_>=k.iter().step_by(3).copied().collect();assert_eq!(h.collect_profiled(&roots).unwrap().0,n-roots.len());assert_eq!(h.collect(&roots),Ok(0));assert_eq!(h.collect(&[]),Ok(roots.len()));assert_eq!(h.bytes(),0);}}
#[test] fn payload_dropped_once(){struct D(Rc<Cell<usize>>);impl Drop for D{fn drop(&mut self){self.0.set(self.0.get()+1)}}let count=Rc::new(Cell::new(0));let mut h=GraphHeap::new(24);let k:Vec<_>=(0..24).map(|_|h.alloc_value(vec![],0,D(count.clone())).unwrap()).collect();assert_eq!(h.collect(&k[..3]),Ok(21));assert_eq!(count.get(),21);assert_eq!(h.collect(&[]),Ok(3));assert_eq!(count.get(),24);drop(h);assert_eq!(count.get(),24);}
