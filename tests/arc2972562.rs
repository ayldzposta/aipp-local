//! Bounded allocator correspondence; logical charges, not physical memory.
use aiplus::{mir,resource_accounting as ra,exceptional_machine::TraceStep};
// Calibrate only the ABI-dependent empty-object base. Payload and edge deltas
// and survivor sets are computed from fixture inputs, not observed accounting.
macro_rules! matrix {
 ($module:ident,$name:ident,$reverse:expr) => {
 #[test] fn $name(){
 use aiplus::$module::{GraphHeap,Handle,HeapError};
 let mut probe=GraphHeap::new(1);probe.alloc_value(vec![],0,0u32).unwrap();let base=probe.bytes();
 let edge=std::mem::size_of::<Handle>();
 for mask in 0..8usize {
 let mut h=GraphHeap::new(3);
 let a=h.alloc_value(vec![],3,11u32).unwrap();
 let b=h.alloc_value(vec![],4,22u32).unwrap();
 let mut edges=Vec::with_capacity(2);edges.push(a);edges.push(a);
 let ccharge=base+5+edges.capacity()*edge;
 let c=h.alloc_value(edges,5,33u32).unwrap();
 let charges=[base+3,base+4,ccharge];let keys=[a,b,c];let values=[11,22,33];
 let before:usize=charges.iter().sum();assert_eq!(h.bytes(),before);
 assert_eq!(h.alloc_value(vec![],0,99),Err(HeapError::Limit));assert_eq!(h.bytes(),before);assert_eq!(h.live(),3);
 let mut roots:Vec<_>=(0..3).filter(|i|mask&(1<<i)!=0).map(|i|keys[i]).collect();
 if $reverse {roots.reverse();}
 let keep=[mask&5!=0,mask&2!=0,mask&4!=0];let count=keep.iter().filter(|&&x|x).count();
 let expected:usize=(0..3).filter(|&i|keep[i]).map(|i|charges[i]).sum();
 assert_eq!(h.collect(&roots).unwrap(),3-count);assert_eq!(h.bytes(),expected);
 assert_eq!(h.alloc_value(vec![],usize::MAX,99),Err(HeapError::Limit));assert_eq!(h.bytes(),expected);assert_eq!(h.live(),count);
 for i in 0..3 {assert_eq!(h.get_value(keys[i]),if keep[i]{Some(&values[i])}else{None});}
 assert_eq!(h.collect(&roots).unwrap(),0);assert_eq!(h.bytes(),expected);
 assert_eq!(h.collect(&[]).unwrap(),count);assert_eq!(h.bytes(),0);assert_eq!(h.live(),0);
 }
 }
 }
}
matrix!(heap,active_heap_rollback_matrix,false);
#[cfg(not(feature="arena-backend"))]
matrix!(arena_heap,arena_heap_rollback_matrix,true);
#[cfg(feature="arena-backend")]
matrix!(heap,arena_heap_rollback_matrix,true);
macro_rules! budget {
 ($module:ident,$name:ident,$payload:expr) => {
 #[test] fn $name(){use aiplus::$module::{GraphHeap,HeapError};
 let mut p=GraphHeap::new(1);p.alloc_value(vec![],0,7u32).unwrap();let base=p.bytes();
 let mut h=GraphHeap::with_budget(4,2*base+$payload);let a=h.alloc_value(vec![],$payload,7u32).unwrap();let b=h.alloc_value(vec![],0,8u32).unwrap();
 assert_eq!(h.alloc_value(vec![],0,9),Err(HeapError::Limit));assert_eq!(h.bytes(),2*base+$payload);
 assert_eq!(h.collect(&[a,a]).unwrap(),1);assert!(!h.contains(b));assert_eq!(h.bytes(),base+$payload);
 assert_eq!(h.alloc_value(vec![],1,9),Err(HeapError::Limit));assert_eq!(h.bytes(),base+$payload);assert_eq!(h.get_value(a),Some(&7));
 let c=h.alloc_value(vec![],0,9).unwrap();assert_ne!(b,c);assert_eq!(h.bytes(),2*base+$payload);assert_eq!(h.get_value(c),Some(&9));
 assert_eq!(h.collect(&[b]),Err(HeapError::InvalidHandle));assert_eq!(h.bytes(),2*base+$payload);assert_eq!(h.live(),2);
 }
 }
}
budget!(heap,active_byte_boundary,8);
#[cfg(not(feature="arena-backend"))]
budget!(arena_heap,arena_byte_boundary,17);
#[cfg(feature="arena-backend")]
budget!(heap,arena_byte_boundary,17);
fn trace()->(mir::Mir,Vec<TraceStep>,Vec<u8>){
 let m=mir::lower(b"fn main(){let a=[42];let b=[a,a];print(b[0][0])}").unwrap();let mut t=vec![];let mut o=vec![];
 mir::run_exceptional_trace(&m,&mut o,&mut t).unwrap();assert_eq!(o,b"42\n");assert_eq!(ra::audit_runtime_attempts(&t,20_000_000).unwrap().committed,2);(m,t,o)
}
#[test]fn production_success(){let(m,t,o)=trace();aiplus::semantic_correspondence::audit_roots(&m,&t,&o,20_000_000).unwrap();let r=ra::audit_runtime_attempts(&t,20_000_000).unwrap();assert_eq!(r.rejected,0);}
#[test]fn forged_before(){let(_,mut t,_)=trace();let a=t.iter_mut().find_map(|s|s.allocation_attempts.first_mut()).unwrap();a.before+=1;assert!(ra::audit_runtime_attempts(&t,20_000_000).is_err());}
#[test]fn forged_after(){let(_,mut t,_)=trace();let a=t.iter_mut().find_map(|s|s.allocation_attempts.first_mut()).unwrap();a.after=Some(a.after.unwrap()+1);assert!(ra::audit_runtime_attempts(&t,20_000_000).is_err());}
#[test]fn forged_pressure(){let(_,mut t,_)=trace();let a=t.iter_mut().find_map(|s|s.allocation_attempts.first_mut()).unwrap();a.pressure=true;assert!(ra::audit_runtime_attempts(&t,20_000_000).is_err());}
#[test]fn portable_units_matrix(){for p in 0..=32u64{for e in 0..=16u64{assert_eq!(ra::pac_units(p,e).unwrap(),1+p+e);}}assert_eq!(ra::pac_units(u64::MAX-1,0).unwrap(),u64::MAX);assert!(ra::pac_units(u64::MAX,0).is_err());assert!(ra::pac_units(0,u64::MAX).is_err());}
#[test]fn budget_rejection(){let(_,t,_)=trace();assert!(ra::audit_runtime_attempts(&t,0).is_err());}
