#[cfg(not(feature="arena-backend"))]
use aiplus::arena_heap::GraphHeap;
#[cfg(feature="arena-backend")]
use aiplus::heap::GraphHeap;
use std::time::Instant;
fn main(){for n in [8usize,24,31,32,33,128]{for pct in [0usize,25,50,75,100]{for round in 0..110{for candidate in [round%2==1,round%2==0]{
 let mut h=GraphHeap::new(n);let keys:Vec<_>=(0..n).map(|i|h.alloc_value(vec![],i,vec![i;4]).unwrap()).collect();let roots=&keys[..n*pct/100];
 let t=Instant::now();let removed=if candidate{h.collect_mortality(roots)}else{h.collect(roots)}.unwrap();let ns=t.elapsed().as_nanos();
 assert_eq!(removed,n-roots.len());assert_eq!(h.live(),roots.len());for (i,k) in keys.iter().enumerate(){assert_eq!(h.contains(*k),i<roots.len());}
 if round>=10{println!("{{\"size\":{},\"keep_pct\":{},\"round\":{},\"candidate\":{},\"collect_ns\":{}}}",n,pct,round,candidate,ns);}
 assert_eq!(h.collect(&[]),Ok(roots.len()));assert_eq!(h.bytes(),0);
 }}}}for _ in 0..1000{let t=Instant::now();std::hint::black_box(());println!("{{\"timer_ns\":{}}}",t.elapsed().as_nanos());}}
