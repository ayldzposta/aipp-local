use aiplus::{heap::{GraphHeap,HeapError},mir,runtime};
#[test] fn payload_lifetime(){let mut h=GraphHeap::new(3);let a=h.alloc_value(vec![],0,42).unwrap();let b=h.alloc_value(vec![a],0,7).unwrap();assert_eq!(h.collect(&[b]),Ok(0));assert_eq!(h.get_value(a),Some(&42));assert_eq!(h.collect(&[]),Ok(2));assert_eq!(h.get_value(a),None);assert_eq!(h.bytes(),0);}
#[test] fn payload_budget(){let mut h=GraphHeap::with_budget(3,1024);let a=h.alloc_value(vec![],0,42).unwrap();let before=h.bytes();assert_eq!(h.alloc_value(vec![a],usize::MAX,9),Err(HeapError::Limit));assert_eq!(h.bytes(),before);assert_eq!(h.get_value(a),Some(&42));}
#[test] fn foreign_payload(){let mut a=GraphHeap::new(2);let mut b=GraphHeap::new(2);let x=a.alloc_value(vec![],0,42).unwrap();assert_eq!(b.alloc_value(vec![x],0,7),Err(HeapError::InvalidHandle));assert_eq!(b.get_value(x),None);}
fn both(src:&str,expected:&[u8]){let mut a=Vec::new();let mut b=Vec::new();runtime::run(src.as_bytes(),&mut a).unwrap();mir::run(&mir::lower(src.as_bytes()).unwrap(),&mut b).unwrap();assert_eq!(a,expected);assert_eq!(b,expected);}
#[test] fn mixed_single(){both("fn main(){var i=0;while i<1000{let x=[i];i=x[0]+1};print(i)}",b"1000\n");}
#[test] fn nested_single(){both("fn main(){let keep=[[42]];var i=0;while i<1000{let x=[[i]];i+=1};print(keep[0][0])}",b"42\n");}
#[test] fn single_operations(){both("fn main(){let x=[42];let y=push(x,7);let z=pop(y);print(length(z));print(z[0])}",b"1\n42\n");}
