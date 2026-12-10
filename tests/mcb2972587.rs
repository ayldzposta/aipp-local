//! MCB fixture exporter; historical RTR oracle reused.
use aiplus::{mir::{self,Mir,Block,Inst,Term,Value},semantic::Type,exceptional_machine::{TraceStep}};
const FUEL:usize=100_000;
fn program(n:usize)->Mir{Mir{slots:vec![Type::Int],blocks:vec![Block{instructions:(0..n).map(|_|Inst::Const(0,Value::Int(7))).collect(),term:Some(Term::Jump(0))}]}}
fn observed(m:&Mir)->(Vec<TraceStep>,Vec<u8>,Option<&'static str>){let mut t=vec![];let mut o=vec![];let e=mir::run_exceptional_trace(m,&mut o,&mut t).err().map(|e|e.code);(t,o,e)}
// Closed single-block scalar loop. Derive instruction position from MIR, never trace.
fn check(m:&Mir,t:&[TraceStep],out:&[u8],error:Option<&str>)->bool{
 if m.slots!=vec![Type::Int]||m.blocks.len()!=1||!matches!(m.blocks[0].term.as_ref(),Some(Term::Jump(0)))||!m.blocks[0].instructions.iter().all(|i|matches!(i,Inst::Const(0,Value::Int(_))))||mir::verify(m).is_err(){return false}
 let period=m.blocks[0].instructions.len()+1;
 if t.len()!=FUEL+1||!out.is_empty()||error!=Some("RUN004"){return false}
 t.iter().enumerate().all(|(i,s)|s.sequence==i&&s.block==0&&s.instruction==i%period&&s.depth==1&&s.frame_ids==[0]&&s.terminal.is_none()&&s.resource_failure==(if i==FUEL{Some("RUN004")}else{None})&& !s.pending&&s.active.is_empty()&&s.continuations.is_empty()&&s.payload_values.is_empty()&&s.return_transfer.is_none()&&s.frame_roots.len()==1&&s.frame_roots[0].is_empty()&&s.frame_handles.len()==1&&s.frame_handles[0].is_empty()&&s.cleanup_ids.len()==1&&s.cleanup_ids[0].is_empty()&&s.resume_ids.len()==1&&s.resume_ids[0].is_empty()&&s.managed_slots.is_empty()&&s.safepoints.is_empty()&&s.allocations.is_empty()&&s.allocation_attempts.is_empty()&&s.allocation_failure.is_none()&&s.rollback.is_none()&&s.resource_events.is_empty()&&s.ownership_events.is_empty()&&s.lifecycle_events.is_empty())
}
#[test]
fn export_mcb_witnesses(){
 use std::io::Write;
 let mut rows=Vec::new();
 for n in [0usize,2,10] {
  let m=program(n); let(t,o,e)=observed(&m); assert!(check(&m,&t,&o,e));
  for s in &t { writeln!(&mut rows,"{}\t{}\t{}\t{}",n,s.sequence,s.instruction,if s.resource_failure.is_some(){1}else{0}).unwrap(); }
 }
 if let Some(path)=std::env::var_os("MCB_WITNESS_PATH"){std::fs::write(path,rows).unwrap();}
}
