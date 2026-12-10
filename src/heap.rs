//! Explicit-root non-moving graph heap. IDs are never recycled.
use std::{collections::HashMap,sync::atomic::{AtomicU64,Ordering}};
static NEXT:AtomicU64=AtomicU64::new(1);
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub struct Handle(u64);
#[derive(Debug,PartialEq,Eq)]
pub enum HeapError { InvalidHandle, Limit }
struct Object<T> { edges:Vec<Handle>, marked:bool, payload:usize, value:T }
pub struct GraphHeap<T> { slots:HashMap<Handle,Object<T>>,limit:usize, bytes:usize, budget:usize }
pub type Heap=GraphHeap<()>;
impl GraphHeap<()> {
 pub fn alloc(&mut self,edges:Vec<Handle>)->Result<Handle,HeapError>{self.alloc_sized(edges,0)}
 pub fn alloc_sized(&mut self,edges:Vec<Handle>,payload:usize)->Result<Handle,HeapError>{self.alloc_value(edges,payload,())}
}
impl<T> GraphHeap<T> {
 pub fn new(limit:usize)->Self{Self::with_budget(limit,usize::MAX)}
 pub fn with_budget(limit:usize,budget:usize)->Self{Self{slots:HashMap::new(),limit,bytes:0,budget}}
 pub fn get_value(&self,h:Handle)->Option<&T>{self.slots.get(&h).map(|o|&o.value)}
 pub fn bytes(&self)->usize{self.bytes}
 fn charge(edges:&Vec<Handle>,payload:usize)->Option<usize>{std::mem::size_of::<Object<T>>().checked_add(edges.capacity().checked_mul(std::mem::size_of::<Handle>())?)?.checked_add(payload)}
 pub fn fits(&self,edges:&Vec<Handle>,payload:usize)->bool{Self::charge(edges,payload).and_then(|n|self.bytes.checked_add(n)).is_some_and(|n|n<=self.budget)&&self.live()<self.limit}
 pub fn alloc_value(&mut self,edges:Vec<Handle>,payload:usize,value:T)->Result<Handle,HeapError>{
  self.validate(&edges)?;if !self.fits(&edges,payload){return Err(HeapError::Limit)}
  let mut old=NEXT.load(Ordering::Relaxed);
  let h=loop{let next=old.checked_add(1).ok_or(HeapError::Limit)?;match NEXT.compare_exchange_weak(old,next,Ordering::Relaxed,Ordering::Relaxed){Ok(_)=>break Handle(old),Err(actual)=>old=actual}};
  self.bytes+=Self::charge(&edges,payload).ok_or(HeapError::Limit)?;self.slots.insert(h,Object{edges,marked:false,payload,value});Ok(h)
 }
 fn validate(&self,hs:&[Handle])->Result<(),HeapError>{if hs.iter().all(|h|self.contains(*h)){Ok(())}else{Err(HeapError::InvalidHandle)}}
 pub fn contains(&self,h:Handle)->bool{self.slots.contains_key(&h)}
 pub fn set_edges(&mut self,h:Handle,edges:Vec<Handle>)->Result<(),HeapError>{self.validate(&edges)?;let o=self.slots.get_mut(&h).ok_or(HeapError::InvalidHandle)?;let old=Self::charge(&o.edges,o.payload).ok_or(HeapError::Limit)?;let new=Self::charge(&edges,o.payload).ok_or(HeapError::Limit)?;let total=(self.bytes-old).checked_add(new).ok_or(HeapError::Limit)?;if total>self.budget{return Err(HeapError::Limit)}o.edges=edges;self.bytes=total;Ok(())}
 pub fn live(&self)->usize{self.slots.len()}
 pub fn collect(&mut self,roots:&[Handle])->Result<usize,HeapError>{
  self.validate(roots)?;let mut work=roots.to_vec();while let Some(h)=work.pop(){let obj=self.slots.get_mut(&h).ok_or(HeapError::InvalidHandle)?;if !obj.marked{obj.marked=true;work.extend_from_slice(&obj.edges);}}
  let before=self.live();let mut bytes=0;self.slots.retain(|_,o|{let keep=o.marked;o.marked=false;if keep{bytes+=Self::charge(&o.edges,o.payload).expect("accounted object");}keep});self.bytes=bytes;Ok(before-self.live())
 }
 pub fn collect_profiled(&mut self,roots:&[Handle])->Result<(usize,u128,u128,u128),HeapError>{
  let t=std::time::Instant::now();self.validate(roots)?;let validation=t.elapsed().as_nanos();let t=std::time::Instant::now();let mut work=roots.to_vec();while let Some(h)=work.pop(){let obj=self.slots.get_mut(&h).ok_or(HeapError::InvalidHandle)?;if !obj.marked{obj.marked=true;work.extend_from_slice(&obj.edges);}}
  let mark=t.elapsed().as_nanos();let t=std::time::Instant::now();let before=self.live();let mut bytes=0;self.slots.retain(|_,o|{let keep=o.marked;o.marked=false;if keep{bytes+=Self::charge(&o.edges,o.payload).expect("accounted object");}keep});self.bytes=bytes;Ok((before-self.live(),validation,mark,t.elapsed().as_nanos()))
 }
}
