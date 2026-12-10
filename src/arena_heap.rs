//! Experimental graph heap with generation and owner checked handles.
use crate::arena::{Arena,Key};
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub struct Handle(Key);
#[derive(Debug,PartialEq,Eq)] pub enum HeapError{InvalidHandle,Limit}
struct Object<T>{edges:Vec<Handle>,marked:bool,payload:usize,value:T}
pub struct GraphHeap<T>{slots:Option<Arena<Object<T>>>,limit:usize,bytes:usize,budget:usize,work:Vec<Handle>}
pub type Heap=GraphHeap<()>;
impl GraphHeap<()> {
 pub fn alloc(&mut self,edges:Vec<Handle>)->Result<Handle,HeapError>{self.alloc_sized(edges,0)}
 pub fn alloc_sized(&mut self,edges:Vec<Handle>,payload:usize)->Result<Handle,HeapError>{self.alloc_value(edges,payload,())}
}
impl<T> GraphHeap<T>{
 pub fn new(limit:usize)->Self{Self::with_budget(limit,usize::MAX)}
 pub fn with_budget(limit:usize,budget:usize)->Self{Self{slots:Arena::new(limit).ok(),limit,bytes:0,budget,work:Vec::new()}}
 pub fn get_value(&self,h:Handle)->Option<&T>{self.slots.as_ref()?.get(h.0).ok().map(|o|&o.value)}
 pub fn bytes(&self)->usize{self.bytes}
 pub fn live(&self)->usize{self.slots.as_ref().map_or(0,|a|a.live())}
 fn charge(edges:&Vec<Handle>,payload:usize)->Option<usize>{std::mem::size_of::<Object<T>>().checked_add(edges.capacity().checked_mul(std::mem::size_of::<Handle>())?)?.checked_add(payload)}
 pub fn contains(&self,h:Handle)->bool{self.slots.as_ref().is_some_and(|a|a.get(h.0).is_ok())}
 fn validate(&self,hs:&[Handle])->Result<(),HeapError>{if hs.iter().all(|h|self.contains(*h)){Ok(())}else{Err(HeapError::InvalidHandle)}}
 pub fn fits(&self,edges:&Vec<Handle>,payload:usize)->bool{self.slots.is_some()&&self.live()<self.limit&&Self::charge(edges,payload).and_then(|n|self.bytes.checked_add(n)).is_some_and(|n|n<=self.budget)}
 pub fn alloc_value(&mut self,edges:Vec<Handle>,payload:usize,value:T)->Result<Handle,HeapError>{self.validate(&edges)?;if !self.fits(&edges,payload){return Err(HeapError::Limit)}let charge=Self::charge(&edges,payload).ok_or(HeapError::Limit)?;let key=self.slots.as_mut().ok_or(HeapError::Limit)?.insert(Object{edges,marked:false,payload,value}).map_err(|_|HeapError::Limit)?;self.bytes+=charge;Ok(Handle(key))}
 pub fn set_edges(&mut self,h:Handle,edges:Vec<Handle>)->Result<(),HeapError>{self.validate(&edges)?;let o=self.slots.as_mut().ok_or(HeapError::InvalidHandle)?.get_mut(h.0).map_err(|_|HeapError::InvalidHandle)?;let old=Self::charge(&o.edges,o.payload).ok_or(HeapError::Limit)?;let new=Self::charge(&edges,o.payload).ok_or(HeapError::Limit)?;let total=(self.bytes-old).checked_add(new).ok_or(HeapError::Limit)?;if total>self.budget{return Err(HeapError::Limit)}o.edges=edges;self.bytes=total;Ok(())}
 pub fn free_capacity(&self)->usize{self.slots.as_ref().map_or(0,|a|a.free_capacity())}
 pub fn collect(&mut self,roots:&[Handle])->Result<usize,HeapError>{
  #[cfg(any(feature="experimental-reserve",feature="experimental-all-dead"))]
  {return self.collect_selected(roots,cfg!(feature="experimental-reserve"),cfg!(feature="experimental-all-dead"));}
  #[cfg(not(any(feature="experimental-reserve",feature="experimental-all-dead")))]
  {self.collect_reference(roots)}
 }
 pub fn collect_reference(&mut self,roots:&[Handle])->Result<usize,HeapError>{self.validate(roots)?;let a=self.slots.as_mut().ok_or(HeapError::Limit)?;self.work.clear();self.work.extend_from_slice(roots);while let Some(h)=self.work.pop(){let o=a.get_mut(h.0).map_err(|_|HeapError::InvalidHandle)?;if !o.marked{o.marked=true;self.work.extend_from_slice(&o.edges);}}let bytes=&mut self.bytes;let removed=a.sweep(|o|{let keep=o.marked;o.marked=false;keep},|o|{*bytes-=Self::charge(&o.edges,o.payload).expect("accounted object");});Ok(removed)}
 pub fn collect_profiled(&mut self,roots:&[Handle])->Result<(usize,u128,u128,u128),HeapError>{let t=std::time::Instant::now();self.validate(roots)?;let validation=t.elapsed().as_nanos();let t=std::time::Instant::now();let a=self.slots.as_mut().ok_or(HeapError::Limit)?;self.work.clear();self.work.extend_from_slice(roots);while let Some(h)=self.work.pop(){let o=a.get_mut(h.0).map_err(|_|HeapError::InvalidHandle)?;if !o.marked{o.marked=true;self.work.extend_from_slice(&o.edges);}}let mark=t.elapsed().as_nanos();let t=std::time::Instant::now();let bytes=&mut self.bytes;let removed=a.sweep(|o|{let keep=o.marked;o.marked=false;keep},|o|{*bytes-=Self::charge(&o.edges,o.payload).expect("accounted object");});Ok((removed,validation,mark,t.elapsed().as_nanos()))}
 pub fn collect_selected(&mut self,roots:&[Handle],reserve:bool,all_dead:bool)->Result<usize,HeapError>{
  if !reserve && !all_dead{return self.collect_reference(roots);}
  self.validate(roots)?;let a=self.slots.as_mut().ok_or(HeapError::Limit)?;
  self.work.clear();self.work.extend_from_slice(roots);
  while let Some(h)=self.work.pop(){let o=a.get_mut(h.0).map_err(|_|HeapError::InvalidHandle)?;if !o.marked{o.marked=true;self.work.extend_from_slice(&o.edges);}}
  if reserve{a.reserve_reclamation();}
  let bytes=&mut self.bytes;
  let remove=|o:Object<T>|{*bytes-=Self::charge(&o.edges,o.payload).expect("accounted object");};
  Ok(if all_dead && roots.is_empty() && a.live()<=32{a.sweep_all_dead(remove)}else{a.sweep(|o|{let keep=o.marked;o.marked=false;keep},remove)})
 }
 /// Independent experimental switches. Reference runtime remains unchanged.
 pub fn collect_ablation(&mut self,roots:&[Handle],mode:ReclaimMode)->Result<usize,HeapError>{
  if mode==ReclaimMode::Reference{return self.collect_reference(roots);}
  if mode==ReclaimMode::DispatchOnly {if std::hint::black_box(roots.is_empty() && self.live()<=32){return self.collect_reference(roots);}return self.collect_reference(roots);}
  self.validate(roots)?;let a=self.slots.as_mut().ok_or(HeapError::Limit)?;
  self.work.clear();self.work.extend_from_slice(roots);
  while let Some(h)=self.work.pop(){let o=a.get_mut(h.0).map_err(|_|HeapError::InvalidHandle)?;if !o.marked{o.marked=true;self.work.extend_from_slice(&o.edges);}}
  if mode==ReclaimMode::ReserveOnly{a.reserve_reclamation();}
  let all_dead=mode==ReclaimMode::AllDead && roots.is_empty() && a.live()<=32;
  let bytes=&mut self.bytes;
  let mut panic=None;
  let mut remove=|o:Object<T>|{*bytes-=Self::charge(&o.edges,o.payload).expect("accounted object");
   if mode==ReclaimMode::PanicSafe {if let Err(e)=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||drop(o))){if panic.is_none(){panic=Some(e);}else{std::process::abort();}}}else{drop(o);}
  };
  let n=if all_dead{a.sweep_all_dead(&mut remove)}else{a.sweep(|o|{let keep=o.marked;o.marked=false;keep},&mut remove)};
  if let Some(e)=panic{std::panic::resume_unwind(e);}Ok(n)
 }
 /// Experimental uninstrumented collector; production collect is unchanged.
 pub fn collect_mortality(&mut self,roots:&[Handle])->Result<usize,HeapError>{
  self.validate(roots)?;let a=self.slots.as_mut().ok_or(HeapError::Limit)?;
  self.work.clear();self.work.extend_from_slice(roots);let mut marked=0;let mut survivor_bytes=0;
  while let Some(h)=self.work.pop(){let o=a.get_mut(h.0).map_err(|_|HeapError::InvalidHandle)?;if !o.marked{o.marked=true;marked+=1;survivor_bytes+=Self::charge(&o.edges,o.payload).expect("accounted object");self.work.extend_from_slice(&o.edges);}}
  let n=a.live();let batch=n<=32 && (marked==n || marked<=n/4);
  let bytes=&mut self.bytes;
  if batch {*bytes=survivor_bytes;}
  Ok(a.sweep_mortality(|o|{let keep=o.marked;o.marked=false;keep},|o|{if !batch{*bytes-=Self::charge(&o.edges,o.payload).expect("accounted object");}},marked))
 }
 pub fn collect_detailed(&mut self,roots:&[Handle],batch:bool)->Result<(usize,u128,u128,u128,crate::arena::SweepCosts),HeapError>{let t=std::time::Instant::now();self.validate(roots)?;let validation=t.elapsed().as_nanos();let t=std::time::Instant::now();let a=self.slots.as_mut().ok_or(HeapError::Limit)?;self.work.clear();self.work.extend_from_slice(roots);while let Some(h)=self.work.pop(){let o=a.get_mut(h.0).map_err(|_|HeapError::InvalidHandle)?;if !o.marked{o.marked=true;self.work.extend_from_slice(&o.edges);}}let mark=t.elapsed().as_nanos();let t=std::time::Instant::now();let bytes=&mut self.bytes;let (removed,costs)=a.sweep_detailed(|o|{let keep=o.marked;o.marked=false;keep},|o|{let t=std::time::Instant::now();*bytes-=Self::charge(&o.edges,o.payload).expect("accounted object");let account=t.elapsed().as_nanos();let t=std::time::Instant::now();drop(o);(account,t.elapsed().as_nanos())},batch);Ok((removed,validation,mark,t.elapsed().as_nanos(),costs))}
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ReclaimMode{Reference,ReserveOnly,DispatchOnly,AllDead,PanicSafe}
