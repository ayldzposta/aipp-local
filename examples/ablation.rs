#[cfg(not(feature="arena-backend"))]
use aiplus::arena_heap::{GraphHeap,ReclaimMode};
#[cfg(feature="arena-backend")]
use aiplus::heap::{GraphHeap,ReclaimMode};
use std::time::Instant;
fn sample<const N:usize>(n:usize,pct:usize,mode:ReclaimMode)->u128{
 let mut h=GraphHeap::new(n);let keys:Vec<_>=(0..n).map(|i|h.alloc_value(vec![],0,[i as u8;N]).unwrap()).collect();let roots=&keys[..n*pct/100];
 let t=Instant::now();let removed=h.collect_ablation(roots,mode).unwrap();let ns=t.elapsed().as_nanos();
 assert_eq!(removed,n-roots.len());for (i,k) in keys.iter().enumerate(){assert_eq!(h.contains(*k),i<roots.len());}assert_eq!(h.collect(&[]),Ok(roots.len()));assert_eq!(h.bytes(),0);ns
}
fn main(){use ReclaimMode::*;for size in [0,32,256]{for n in [8,24,31,32,33,128]{for pct in [0,25,50,75,100]{for (name,mode) in [("aa",Reference),("reserve",ReserveOnly),("dispatch",DispatchOnly),("all_dead",AllDead),("panic_safe",PanicSafe)]{for round in 0..210{for candidate in [round%2==1,round%2==0]{let m=if candidate{mode}else{Reference};let ns=match size{0=>sample::<0>(n,pct,m),32=>sample::<32>(n,pct,m),_=>sample::<256>(n,pct,m)};if round>=10{println!("{{\"payload\":{},\"size\":{},\"keep_pct\":{},\"mode\":\"{}\",\"round\":{},\"candidate\":{},\"ns\":{}}}",size,n,pct,name,round,candidate,ns);}}}}}}}}
