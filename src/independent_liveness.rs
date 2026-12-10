//! Diagnostic backward reachability of uses before definitions, independent of runtime maps.
use crate::{Diagnostic,mir::{self,Mir,Inst,Term}};
use std::collections::BTreeSet;
pub type Maps=Vec<Vec<Vec<usize>>>;
fn exhausted()->Diagnostic{Diagnostic{code:"SRA001",start:0,end:0,message:"independent liveness budget exceeded"}}
fn charge(b:&mut usize,n:usize)->Result<(),Diagnostic>{*b=b.checked_sub(n).ok_or_else(exhausted)?;Ok(())}
/// Propagate each use backwards along instruction edges until a definition kills it.
/// Cleanup uses are conservatively pinned globally, as cleanup dispatch is contextual.
pub fn solve(m:&Mir,budget:&mut usize)->Result<Maps,Diagnostic>{
 mir::verify_with_budget(m,budget)?;
 let mut offsets=vec![0];for b in &m.blocks{offsets.push(offsets.last().copied().unwrap()+b.instructions.len()+1);}
 let n=*offsets.last().unwrap();charge(budget,n.saturating_mul(4))?;
 let mut pred=vec![Vec::new();n];let mut uses=vec![Vec::new();n];let mut defs=vec![None;n];let mut pinned=BTreeSet::new();let mut cleanup=vec![];
 for (b,block) in m.blocks.iter().enumerate(){let base=offsets[b];for (i,inst) in block.instructions.iter().enumerate(){let p=base+i;let (u,d)=mir::operands(inst);charge(budget,u.len()+1)?;uses[p]=u;defs[p]=d;pred[p+1].push(p);if let Inst::PushCleanup(c)=inst{cleanup.push(*c);}}
 let p=base+block.instructions.len();match block.term.as_ref().unwrap(){Term::Jump(t)=>pred[offsets[*t]].push(p),Term::Branch(a,t,f)=>{uses[p].push(*a);pred[offsets[*t]].push(p);pred[offsets[*f]].push(p);},Term::ReturnValue(a)=>uses[p].push(*a),_=>{}}}
 let mut seen=BTreeSet::new();while let Some(b)=cleanup.pop(){charge(budget,1)?;if !seen.insert(b){continue}for p in offsets[b]..offsets[b+1]{charge(budget,uses[p].len()+1)?;pinned.extend(uses[p].iter().copied());}match m.blocks[b].term.as_ref().unwrap(){Term::Jump(t)=>cleanup.push(*t),Term::Branch(_,t,f)=>{cleanup.push(*t);cleanup.push(*f);},_=>{}}}
 let mut live=vec![BTreeSet::new();n];let mut work=vec![];for (p,u) in uses.iter().enumerate(){for &v in u{charge(budget,1)?;if live[p].insert(v){work.push((p,v));}}}
 while let Some((p,v))=work.pop(){charge(budget,pred[p].len()+1)?;for &q in &pred[p]{if defs[q]!=Some(v)&&live[q].insert(v){work.push((q,v));}}}
 let mut maps=vec![];for b in 0..m.blocks.len(){let mut row=vec![];for p in offsets[b]..offsets[b+1]{charge(budget,live[p].len()+pinned.len()+1)?;row.push(live[p].union(&pinned).copied().collect());}maps.push(row);}Ok(maps)
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SlotState(u8);
impl SlotState{
 pub const UNINITIALIZED:Self=Self(1);pub const SCALAR:Self=Self(2);pub const MANAGED:Self=Self(4);
 pub fn join(self,other:Self)->Self{Self(self.0|other.0)}
 pub fn must_managed(self)->bool{self==Self::MANAGED}
 pub fn may_managed(self)->bool{self.0&4!=0}
 pub fn may_uninitialized(self)->bool{self.0&1!=0}
}
/// Typed destination transfer on a successful instruction. Copy preserves source state.
pub fn transfer(m:&Mir,i:&Inst,slots:&mut [SlotState]){
 if let Some(d)=mir::operands(i).1{let state=match i{Inst::Copy(_,a)=>slots[*a],_=>typed_state(&m.slots[d])};slots[d]=state;}
}
pub fn typed_state(t:&crate::semantic::Type)->SlotState{use crate::semantic::Type;match t{Type::Int|Type::Bool|Type::Decimal|Type::Unit=>SlotState::SCALAR,_=>SlotState::MANAGED}}
