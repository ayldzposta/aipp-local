use aiplus::heap::{Heap,Handle,HeapError};
#[test]
fn connected_lifetime() {
 let mut h=Heap::new(16); let mut ids:Vec<Handle>=vec![]; let mut rows=String::new();
 let mut record=|op:usize,arg:usize,h:&Heap,ids:&[Handle],result:usize| {
  let mask=ids.iter().enumerate().filter(|(_,x)|h.contains(**x)).fold(0usize,|m,(i,_)|m|(1<<i));
  assert_eq!(h.live(),mask.count_ones() as usize);
  rows.push_str(&format!("{} {} {} {} {}\n",op,arg,ids.len(),mask,result));
 };
 for edges in [vec![],vec![],vec![0usize]] {
  let a=h.alloc(edges.iter().map(|&i|ids[i]).collect()).unwrap(); assert!(!ids.contains(&a));ids.push(a);record(0,edges.first().map_or(0,|i|i+1),&h,&ids,0);
 }
 let n=h.collect(&[ids[2]]).unwrap();record(1,4,&h,&ids,n);assert_eq!(n,1);assert!(h.contains(ids[0]));assert!(!h.contains(ids[1]));
 assert_eq!(h.alloc(vec![ids[1]]),Err(HeapError::InvalidHandle));record(2,1,&h,&ids,1);
 let a=h.alloc(vec![]).unwrap();assert!(!ids.contains(&a));ids.push(a);record(0,0,&h,&ids,0);
 let n=h.collect(&[]).unwrap();record(1,0,&h,&ids,n);assert_eq!(n,3);
 let n=h.collect(&[]).unwrap();record(1,0,&h,&ids,n);assert_eq!(n,0);
 assert_eq!(h.collect(&[ids[0]]),Err(HeapError::InvalidHandle));record(3,0,&h,&ids,1);
 if let Ok(p)=std::env::var("MLR_WITNESS_PATH"){std::fs::write(p,rows).unwrap();}
}
