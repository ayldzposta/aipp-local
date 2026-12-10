//! Diagnostic CFG projection. CallContinuation is a same-block return-site summary.
//! AbortUnwind is conditional on a pending panic; Panic is conditional on no pending panic.
//! Instruction edges and matched call/cleanup site summaries are additional diagnostic data.
//! Dynamic unwind continuation and Result branch provenance are not certified.
use crate::{Diagnostic,mir::{self,Mir,Inst,Term,InstructionSite, CleanupReason}};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)] pub enum Kind { Normal, Register, Call, Panic, UnwindExit, CleanupResume, Return, CallContinuation, AbortUnwind }
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)] pub struct Edge {pub block:usize,pub instruction:usize,pub target:Option<usize>,pub kind:Kind}
#[derive(Debug)] pub struct Report {pub guarded_edges:Vec<GuardedEdge>,pub edges:Vec<Edge>,pub complete:bool,pub instruction_edges:Vec<InstructionEdge>,pub calls:Vec<CallSite>,pub cleanups:Vec<CleanupSite>}
/// Context-sensitive consumers must match cleanup identity and call site, not take arbitrary returns.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct InstructionEdge {pub from:InstructionSite,pub to:Option<InstructionSite>,pub kind:Kind,pub cleanup_id:Option<usize>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct CallSite {pub call:InstructionSite,pub callee:usize,pub resume:InstructionSite,pub unwind_cleanup:Option<usize>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct CleanupSite {pub dispatch:InstructionSite,pub cleanup_id:usize,pub resume:InstructionSite,pub reason:CleanupReason}
/// Guarded local projection; call returns and unwind exits require a dynamic stack.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Guard { Always, NoPendingPanic, PendingPanic, MatchingCleanup(usize), MatchingCall(InstructionSite) }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct GuardedEdge {pub edge:InstructionEdge,pub guard:Guard}
pub fn analyze(m:&Mir)->Result<Report,Diagnostic>{
 analyze_with_limit(m,20_000_000)
}
/// Caller-supplied limit cannot exceed the production ceiling.
pub fn analyze_with_limit(m:&Mir,limit:usize)->Result<Report,Diagnostic>{
 let mut budget=limit.min(20_000_000);
 mir::verify_with_budget(m,&mut budget)?;
 let owners=mir::cleanup_owners(m,&mut budget)?;let mut calls=Vec::new();let mut cleanups=Vec::new();let mut states=BTreeMap::new();let mut queue=VecDeque::new();let mut edges=BTreeSet::new();
 states.insert(0,Vec::<usize>::new());queue.push_back(0);
 for b in &m.blocks{for i in &b.instructions{if let Inst::Invoke(_,t,_,_)=i{if !states.contains_key(t){states.insert(*t,vec![]);queue.push_back(*t);}}}}
 let mut work=0usize;
 while let Some(b)=queue.pop_front(){work=work.saturating_add(states[&b].len()+1);if work>2_000_000 || work>budget{return Err(Diagnostic{code:"SRA001",start:0,end:0,message:"exceptional analysis budget exceeded"});}let mut active=states[&b].clone();let block=&m.blocks[b];let mut next=vec![];
 for (j,i) in block.instructions.iter().enumerate(){
 work=work.saturating_add(active.len()+1);if work>2_000_000 || work>budget{return Err(Diagnostic{code:"SRA001",start:0,end:0,message:"exceptional analysis budget exceeded"});}
 let mut emit=|kind,target|{edges.insert(Edge{block:b,instruction:j,target,kind});};
 match i{Inst::PushCleanup(t)=>{emit(Kind::Register,Some(*t));next.push((*t,active.clone()));active.push(*t);},Inst::RunCleanup(t)|Inst::RunCleanupExit(t,_)=>{active.pop();emit(Kind::Normal,Some(*t));cleanups.push(CleanupSite{dispatch:InstructionSite{block:b,instruction:j},cleanup_id:*t,resume:InstructionSite{block:b,instruction:j+1},reason:match i{Inst::RunCleanupExit(_,r)=>*r,_=>CleanupReason::Normal}}); },Inst::PopCleanup=>{active.pop();},Inst::Invoke(_,t,_,_)=>{calls.push(CallSite{call:InstructionSite{block:b,instruction:j},callee:*t,resume:InstructionSite{block:b,instruction:j+1},unwind_cleanup:active.last().copied()});emit(Kind::Call,Some(*t));emit(Kind::CallContinuation,Some(b));emit(Kind::AbortUnwind,None);emit(Kind::Panic,active.last().copied());if active.is_empty(){emit(Kind::UnwindExit,None);}},Inst::Panic(_)|Inst::Assert(..)|Inst::Binary(..)|Inst::BinaryAt(..)|Inst::Index(..)|Inst::Builtin(..)=>{emit(Kind::AbortUnwind,None);emit(Kind::Panic,active.last().copied());if active.is_empty(){emit(Kind::UnwindExit,None);}},_=>{}}
 }
 let j=block.instructions.len();let mut emit=|kind,target|{edges.insert(Edge{block:b,instruction:j,target,kind});};
 match block.term.as_ref().unwrap(){Term::Jump(t)=>{emit(Kind::Normal,Some(*t));next.push((*t,active.clone()));},Term::Branch(_,a,c)=>{for t in [a,c]{emit(Kind::Normal,Some(*t));next.push((*t,active.clone()));}},Term::CleanupEnd=>{emit(Kind::CleanupResume,active.last().copied());if active.is_empty(){emit(Kind::UnwindExit,None);}},Term::Return|Term::ReturnValue(_)=>emit(Kind::Return,None)}
 for (t,s) in next{if let Some(old)=states.get(&t){if old!=&s{return Err(Diagnostic{code:"MIR002",start:0,end:0,message:"inconsistent exceptional cleanup state"});}}else{states.insert(t,s);queue.push_back(t);}}
 }
 let mut instruction_edges=Vec::new();
 for e in &edges {if e.kind==Kind::CleanupResume{continue}let from=InstructionSite{block:e.block,instruction:e.instruction};let to=e.target.map(|block|InstructionSite{block,instruction:if e.kind==Kind::CallContinuation{e.instruction+1}else{0}});instruction_edges.push(InstructionEdge{from,to,kind:e.kind,cleanup_id:None});}
 for (&b,_) in &states {for (j,i) in m.blocks[b].instructions.iter().enumerate(){if !matches!(i,Inst::RunCleanup(_)|Inst::RunCleanupExit(..)|Inst::Invoke(..)|Inst::Panic(_)){instruction_edges.push(InstructionEdge{from:InstructionSite{block:b,instruction:j},to:Some(InstructionSite{block:b,instruction:j+1}),kind:Kind::Normal,cleanup_id:None});}}}
 for (b,owner) in owners.iter().enumerate(){if matches!(m.blocks[b].term.as_ref(),Some(Term::CleanupEnd)){for c in &cleanups{work=work.saturating_add(1);if work>budget||work>2_000_000{return Err(Diagnostic{code:"SRA001",start:0,end:0,message:"exceptional analysis budget exceeded"})}if *owner==Some(c.cleanup_id){instruction_edges.push(InstructionEdge{from:InstructionSite{block:b,instruction:m.blocks[b].instructions.len()},to:Some(c.resume),kind:Kind::CleanupResume,cleanup_id:*owner});}}}}
 let guarded_edges=instruction_edges.iter().filter(|e|e.kind!=Kind::Register && !(e.kind==Kind::UnwindExit && matches!(m.blocks[e.from.block].term.as_ref(),Some(Term::CleanupEnd)) && e.from.instruction==m.blocks[e.from.block].instructions.len())).map(|e|GuardedEdge{edge:*e,guard:match e.kind{Kind::Panic|Kind::UnwindExit=>Guard::NoPendingPanic,Kind::AbortUnwind=>Guard::PendingPanic,Kind::CleanupResume=>Guard::MatchingCleanup(e.cleanup_id.expect("resume identity")),Kind::CallContinuation=>Guard::MatchingCall(e.from),_=>Guard::Always}}).collect();
 Ok(Report{guarded_edges,edges:edges.into_iter().collect(),complete:false,instruction_edges,calls,cleanups})
}
