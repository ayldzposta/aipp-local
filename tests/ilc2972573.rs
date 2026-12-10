//! Independent finite lifecycle replay; fixture-level runtime correspondence only.
use aiplus::{mir,cleanup_audit::{self,Lifecycle as L},exceptional_machine::{TraceStep,PanicState}};
use std::collections::BTreeMap;
#[derive(Clone,Debug,Default,PartialEq,Eq)]
struct Model { states:Vec<(usize,usize,L)>, pending:BTreeMap<usize,Vec<usize>>, running:BTreeMap<usize,Vec<usize>> }
impl Model {
 fn step(&mut self,f:usize,c:usize,id:usize,from:Option<L>,to:L)->bool {
  if to==L::Registered {if id!=self.states.len()||from.is_some(){return false} self.states.push((f,c,to));self.pending.entry(f).or_default().push(id);return true}
  let Some(&(frame,cleanup,state))=self.states.get(id) else{return false};
  if (frame,cleanup,Some(state))!=(f,c,from){return false}
  let stack=match (state,to){
   (L::Registered,L::Executing)|(L::Registered,L::Aborted)=>self.pending.entry(f).or_default(),
   (L::Executing,L::Completed|L::Interrupted|L::Aborted)=>self.running.entry(f).or_default(),_=>return false};
  if matches!(to,L::Executing|L::Completed) {if stack.last()!=Some(&id){return false}stack.pop();}
  else {let Some(pos)=stack.iter().position(|&x|x==id) else{return false};stack.remove(pos);}
  if to==L::Executing{self.running.entry(f).or_default().push(id)} self.states[id].2=to;true
 }
 fn inv(&self)->bool {
  let mut seen=vec![0;self.states.len()];
  for (map,phase) in [(&self.pending,L::Registered),(&self.running,L::Executing)]{for (&f,ids) in map{for &id in ids{if self.states.get(id).map(|x|(x.0,x.2))!=Some((f,phase)){return false}seen[id]+=1;}}}
  self.states.iter().zip(seen).all(|(x,n)|n==if matches!(x.2,L::Registered|L::Executing){1}else{0})
 }
 fn terminal(&self)->bool{self.inv()&&self.states.iter().all(|x|!matches!(x.2,L::Registered|L::Executing))}
}
fn replay(t:&[TraceStep])->Option<(Vec<usize>,Vec<L>)>{let mut m=Model::default();let mut dispatch=vec![];
 for (seq,s) in t.iter().enumerate(){if s.sequence!=seq||s.resource_failure.is_some()||s.depth!=s.frame_ids.len()||s.cleanup_ids.len()!=s.depth||s.resume_ids.len()!=s.depth{return None}
 if s.terminal.is_some()&&(seq+1!=t.len()||s.depth!=0||!s.lifecycle_events.is_empty()){return None}
 for (i,&f) in s.frame_ids.iter().enumerate(){if m.pending.get(&f).map(Vec::as_slice).unwrap_or(&[])!=s.cleanup_ids[i].as_slice()||m.running.get(&f).map(Vec::as_slice).unwrap_or(&[])!=s.resume_ids[i].as_slice(){return None}}
 for (&f,ids) in m.pending.iter().chain(m.running.iter()){if !ids.is_empty()&&!s.frame_ids.contains(&f){return None}}
 for (ord,e) in s.lifecycle_events.iter().enumerate(){if e.ordinal!=ord||e.event.sequence!=seq||e.event.site.block!=s.block||e.event.site.instruction!=s.instruction||!s.frame_ids.contains(&e.frame)||!m.step(e.frame,e.cleanup,e.registration,e.event.from,e.event.to)||!m.inv(){return None}if e.event.to==L::Executing{dispatch.push(e.registration)}}
 }if t.last()?.terminal.is_none()||!m.terminal(){return None}Some((dispatch,m.states.into_iter().map(|x|x.2).collect()))}
const NEST:&str="fn f(){defer{print(2)};defer{print(3)};panic(\"first\")}\nfn main(){defer{print(1)};f()}";
fn fixture(src:&str,out:&[u8],err:Option<&str>,term:PanicState,order:&[usize],states:&[L])->Vec<TraceStep>{let m=mir::lower(src.as_bytes()).unwrap();let mut t=vec![];let mut o=vec![];let e=mir::run_exceptional_trace(&m,&mut o,&mut t).err().map(|x|x.code);assert_eq!(e,err);assert_eq!(o,out);assert_eq!(t.last().unwrap().terminal,Some(term));assert_eq!(replay(&t),Some((order.to_vec(),states.to_vec())));cleanup_audit::dlc_check(&m,&t,&o,20_000_000).unwrap();t}
fn nested()->Vec<TraceStep>{fixture(NEST,b"3\n2\n1\n",Some("RUN006"),PanicState::Unhandled,&[2,1,0],&[L::Completed;3])}
#[test]fn nested_unwind(){nested();}
#[test]fn double_panic(){fixture("fn f(){defer{print(2)};defer{panic(\"second\")};panic(\"first\")}\nfn main(){defer{print(1)};f()}",b"",Some("RUN006"),PanicState::Aborted,&[2],&[L::Aborted;3]);}
#[test]fn interrupted_return(){fixture("fn f()->Int{defer{print(1)};defer{panic(\"x\")};return 42}\nfn main(){defer{print(9)};print(f())}",b"1\n9\n",Some("RUN006"),PanicState::Unhandled,&[2,1,0],&[L::Completed,L::Completed,L::Interrupted]);}
#[test]fn normal(){fixture("fn main(){defer{print(1)};defer{print(2)};print(3)}",b"3\n2\n1\n",None,PanicState::Finished,&[1,0],&[L::Completed;2]);}
#[test]fn finite_histories(){for n in 0..128{let mut m=Model::default();for i in 0..n{assert!(m.step(0,i,i,None,L::Registered));assert!(m.inv());}for i in (0..n).rev(){assert!(m.step(0,i,i,Some(L::Registered),L::Executing));assert!(m.inv());assert!(m.step(0,i,i,Some(L::Executing),L::Completed));assert!(m.inv());}assert!(m.terminal());}}
#[test]fn duplicate_registration(){let mut m=Model::default();assert!(m.step(0,0,0,None,L::Registered));let before=m.clone();assert!(!m.step(0,0,0,None,L::Registered));assert_eq!(m,before);}
#[test]fn double_dispatch(){let mut m=Model::default();assert!(m.step(0,0,0,None,L::Registered));assert!(m.step(0,0,0,Some(L::Registered),L::Executing));let before=m.clone();assert!(!m.step(0,0,0,Some(L::Registered),L::Executing));assert_eq!(m,before);}
#[test]fn non_lifo(){let mut m=Model::default();assert!(m.step(0,0,0,None,L::Registered));assert!(m.step(0,1,1,None,L::Registered));let before=m.clone();assert!(!m.step(0,0,0,Some(L::Registered),L::Executing));assert_eq!(m,before);}
#[test]fn coordinated_mutation(){let mut t=nested();assert!(replay(&t).is_some());let mut changed=0;for s in &mut t{for e in &mut s.lifecycle_events{e.registration+=10;changed+=1}for ids in s.cleanup_ids.iter_mut().chain(s.resume_ids.iter_mut()){for id in ids{*id+=10}}}assert!(changed>0);assert!(replay(&t).is_none());}
#[test]fn missing_terminal(){let mut t=nested();assert!(replay(&t).is_some());assert!(t.pop().unwrap().terminal.is_some());assert!(replay(&t).is_none());}
