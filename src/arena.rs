//! Experimental slot arena; not used by production VM.
use std::sync::atomic::{AtomicU64,Ordering};
static OWNER:AtomicU64=AtomicU64::new(1);
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub struct Key {owner:u64,index:usize,generation:u64}
#[derive(Debug,PartialEq,Eq)] pub enum ArenaError {Limit,Invalid}
struct Slot<T>{generation:u64,value:Option<T>,position:usize}
pub struct Arena<T>{owner:u64,slots:Vec<Slot<T>>,free:Vec<usize>,limit:usize,live:usize,active:Vec<usize>}
impl<T> Arena<T>{
 pub fn new(limit:usize)->Result<Self,ArenaError>{let mut old=OWNER.load(Ordering::Relaxed);let owner=loop{let next=old.checked_add(1).ok_or(ArenaError::Limit)?;match OWNER.compare_exchange_weak(old,next,Ordering::Relaxed,Ordering::Relaxed){Ok(_)=>break old,Err(n)=>old=n}};Ok(Self{owner,slots:Vec::new(),free:Vec::new(),limit,live:0,active:Vec::new()})}
 pub fn insert(&mut self,value:T)->Result<Key,ArenaError>{if self.live>=self.limit{return Err(ArenaError::Limit)}let index=if let Some(i)=self.free.pop(){self.slots[i].value=Some(value);i}else{if self.slots.len()>=self.limit{return Err(ArenaError::Limit)}let i=self.slots.len();self.slots.push(Slot{generation:1,value:Some(value),position:0});i};self.slots[index].position=self.active.len();self.active.push(index);self.live+=1;Ok(Key{owner:self.owner,index,generation:self.slots[index].generation})}
 pub fn get(&self,k:Key)->Result<&T,ArenaError>{if k.owner!=self.owner{return Err(ArenaError::Invalid)}let s=self.slots.get(k.index).ok_or(ArenaError::Invalid)?;if s.generation!=k.generation{return Err(ArenaError::Invalid)}s.value.as_ref().ok_or(ArenaError::Invalid)}
 pub fn remove(&mut self,k:Key)->Result<T,ArenaError>{self.get(k)?;Ok(self.remove_index(k.index))}
 pub fn get_mut(&mut self,k:Key)->Result<&mut T,ArenaError>{self.get(k)?;self.slots[k.index].value.as_mut().ok_or(ArenaError::Invalid)}
 fn remove_index(&mut self,index:usize)->T{
  let position=self.slots[index].position;
  self.active.swap_remove(position);
  if let Some(&moved)=self.active.get(position){self.slots[moved].position=position;}
  let s=&mut self.slots[index];let value=s.value.take().expect("active slot");self.live-=1;
  if let Some(g)=s.generation.checked_add(1){s.generation=g;self.free.push(index);}
  value
 }
 pub fn keys(&self)->impl Iterator<Item=Key>+'_ {self.active.iter().map(move |&index|Key{owner:self.owner,index,generation:self.slots[index].generation})}
 /// Visit only occupied slots. A swapped-in slot is visited before advancing.
 pub(crate) fn sweep(&mut self,mut keep:impl FnMut(&mut T)->bool,mut removed:impl FnMut(T))->usize{
  // Small heaps: walk backwards. The swapped-in tail was already visited
  // and retained, so no second predicate evaluation or position lookup is needed.
  if self.active.len()<=32 {
   // Existing free-list capacity is reused; no speculative reservation.
   let mut count=0;
   for position in (0..self.active.len()).rev(){
    let index=self.active[position];
    if !keep(self.slots[index].value.as_mut().expect("active slot")){
     let tail=self.active.pop().expect("active slot");
     if position<self.active.len(){self.active[position]=tail;self.slots[tail].position=position;}
     let slot=&mut self.slots[index];let value=slot.value.take().expect("active slot");
     self.live-=1;
     if let Some(g)=slot.generation.checked_add(1){slot.generation=g;self.free.push(index);}
     removed(value);count+=1;
    }
   }
   return count;
  }
  let mut i=0;let mut count=0;
  while i<self.active.len(){let index=self.active[i];if keep(self.slots[index].value.as_mut().expect("active slot")){i+=1;}else{removed(self.remove_index(index));count+=1;}}
  count
 }
 /// Experimental: reserve free-list capacity independently of traversal.
 pub(crate) fn reserve_reclamation(&mut self){self.free.reserve(self.active.len());}
 /// Empty root set proves every object dead. Commit each slot before dropping.
 pub(crate) fn sweep_all_dead(&mut self,mut removed:impl FnMut(T))->usize{
  let mut count=0;
  while let Some(index)=self.active.pop(){
   let slot=&mut self.slots[index];let value=slot.value.take().expect("active slot");self.live-=1;
   if let Some(g)=slot.generation.checked_add(1){slot.generation=g;self.free.push(index);}
   count+=1;removed(value);
  }count
 }
 /// Experimental small-heap reclamation. No per-object clocks.
 /// Classification is read-only; commit each removal before invoking its destructor.
 pub(crate) fn sweep_mortality(&mut self, mut keep:impl FnMut(&mut T)->bool,
  mut removed:impl FnMut(T), marked:usize)->usize {
  let n=self.active.len();
  if n>32 || marked>n || (marked!=n && marked>n/4) {
   return self.sweep(keep,removed);
  }
  if marked==n { for &i in &self.active { assert!(keep(self.slots[i].value.as_mut().expect("active slot"))); } return 0; }
  // Stage only indices, not payloads. Reserve before changing the arena.
  let mut dead=[0usize;32]; let mut count=0;
  for &i in &self.active { if !keep(self.slots[i].value.as_mut().expect("active slot")) {dead[count]=i;count+=1;} }
  self.free.reserve(count);
  // Commit removals individually so a panicking destructor cannot strand slots.
  // Batch free-list insertion is performed before payload destruction below.
  let mut values:[Option<T>;32]=std::array::from_fn(|_|None);
  let mut reusable=[0usize;32];let mut nr=0;
  for (j,&i) in dead[..count].iter().enumerate(){
   if marked!=0 {let position=self.slots[i].position;
   self.active.swap_remove(position);
   if let Some(&moved)=self.active.get(position){self.slots[moved].position=position;}}
   let slot=&mut self.slots[i];values[j]=slot.value.take();
   if let Some(g)=slot.generation.checked_add(1){slot.generation=g;reusable[nr]=i;nr+=1;}
  }
  if marked==0 {self.active.clear();}
  self.live-=count;self.free.extend_from_slice(&reusable[..nr]);
  // Caller must account for the entire batch before destructors can run.
  for value in values.into_iter().flatten(){removed(value);}
  count
 }
 /// Experimental diagnostic path. Timers intentionally perturb execution.
 pub(crate) fn sweep_detailed(&mut self, mut keep:impl FnMut(&mut T)->bool,
  mut removed:impl FnMut(T)->(u128,u128), batch:bool)->(usize,SweepCosts){
  use std::time::Instant;
  let mut c=SweepCosts::default(); let mut count=0;
  // Batch path is restricted to small heaps; classify once and compact survivors.
  if batch && self.active.len()<=32 {
   let mut write=0; let n=self.active.len();
   let mut dead:[Option<T>;32]=std::array::from_fn(|_|None);
   for read in 0..n {
    let index=self.active[read]; let t=Instant::now();
    let live=keep(self.slots[index].value.as_mut().expect("active slot")); c.predicate_ns+=t.elapsed().as_nanos();
    if live {let t=Instant::now(); self.active[write]=index;self.slots[index].position=write;write+=1;c.index_ns+=t.elapsed().as_nanos();continue;}
    let t=Instant::now();let slot=&mut self.slots[index];let value=slot.value.take().expect("active slot");self.live-=1;c.take_ns+=t.elapsed().as_nanos();
    let t=Instant::now();let reusable=if let Some(g)=slot.generation.checked_add(1){slot.generation=g;true}else{false};c.generation_ns+=t.elapsed().as_nanos();
    let t=Instant::now();if reusable{self.free.push(index);}c.free_ns+=t.elapsed().as_nanos();
    dead[count]=Some(value);count+=1;
   }
   let t=Instant::now();self.active.truncate(write);c.index_ns+=t.elapsed().as_nanos();
   for value in dead.into_iter().flatten(){let (a,d)=removed(value);c.account_ns+=a;c.drop_ns+=d;}
  }else{
   let mut i=0;while i<self.active.len(){let index=self.active[i];let t=Instant::now();let live=keep(self.slots[index].value.as_mut().expect("active slot"));c.predicate_ns+=t.elapsed().as_nanos();if live{i+=1;continue;}
    let t=Instant::now();self.active.swap_remove(i);if let Some(&moved)=self.active.get(i){self.slots[moved].position=i;}c.index_ns+=t.elapsed().as_nanos();
    let t=Instant::now();let slot=&mut self.slots[index];let value=slot.value.take().expect("active slot");self.live-=1;c.take_ns+=t.elapsed().as_nanos();
    let t=Instant::now();let reusable=if let Some(g)=slot.generation.checked_add(1){slot.generation=g;true}else{false};c.generation_ns+=t.elapsed().as_nanos();
    let t=Instant::now();if reusable{self.free.push(index);}c.free_ns+=t.elapsed().as_nanos();let (a,d)=removed(value);c.account_ns+=a;c.drop_ns+=d;count+=1;
   }
  }(count,c)
 }
 pub(crate) fn free_capacity(&self)->usize{self.free.capacity()}
 pub fn live(&self)->usize{self.live}
}

#[derive(Default,Debug)] pub struct SweepCosts {pub predicate_ns:u128,pub index_ns:u128,pub take_ns:u128,pub generation_ns:u128,pub free_ns:u128,pub account_ns:u128,pub drop_ns:u128}
