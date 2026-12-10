#[cfg(not(feature="arena-backend"))] use aiplus::arena_heap::GraphHeap;
#[cfg(feature="arena-backend")] use aiplus::heap::GraphHeap;
use std::time::Instant;
fn sample(n:usize,pct:usize,cycles:usize,mode:usize)->(u128,u128,usize){
 let mut h=GraphHeap::new(n);let mut keys=Vec::with_capacity(n);let mut gc=0;let t=Instant::now();
 for _ in 0..cycles{while keys.len()<n{let k=h.alloc_value(vec![],32,[0u8;32]).unwrap();keys.push(k);}
 let keep=n*pct/100;let start=Instant::now();let removed=h.collect_selected(&keys[..keep],mode&1!=0,mode&2!=0).unwrap();gc+=start.elapsed().as_nanos();assert_eq!(removed,n-keep);keys.truncate(keep);}
 let total=t.elapsed().as_nanos();let cap=h.free_capacity();assert_eq!(h.collect_reference(&[]),Ok(keys.len()));assert_eq!(h.bytes(),0);(gc,total,cap)
}
fn main(){for n in [8,24,32,33,128]{for pct in [0,25,75,100]{for cycles in [1,10,100,1000]{for mode in 0..4{for round in 0..110{for candidate in [round%2==1,round%2==0]{let (gc,total,cap)=sample(n,pct,cycles,if candidate{mode}else{0});if round>=10{println!("{{\"n\":{},\"pct\":{},\"cycles\":{},\"mode\":{},\"round\":{},\"candidate\":{},\"gc\":{},\"total\":{},\"free_capacity\":{}}}",n,pct,cycles,mode,round,candidate,gc,total,cap);}}}}}}}}
