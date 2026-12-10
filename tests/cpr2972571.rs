//! Fixture-specific independent frame-path oracle; not universal refinement.
use aiplus::{mir::{self,Value},exceptional_machine::{TraceStep,PanicState},semantic_correspondence::tac_check};
const NORMAL:&str="fn f(a:Int)->Int{return a}\nfn main(){print(f(42))}";
const PANIC:&str="fn f()->Int{panic(\"x\");return 42}\nfn main(){print(f())}";
const NESTED:&str="fn f(){defer{print(2)};panic(\"x\")}\nfn main(){defer{print(1)};f()}";
const ABORT:&str="fn main(){defer{print(1)};defer{panic(\"y\")};panic(\"x\")}";
fn run(src:&str)->(mir::Mir,Vec<TraceStep>,Vec<u8>,Option<&'static str>){let m=mir::lower(src.as_bytes()).unwrap();let mut t=vec![];let mut o=vec![];let e=mir::run_exceptional_trace(&m,&mut o,&mut t).err().map(|e|e.code);(m,t,o,e)}
// Expected paths are authored from fixture semantics, never from observed traces.
fn check(t:&[TraceStep],path:&[&[usize]],terminal:PanicState,transfer:Option<Value>)->bool{
 if t.is_empty(){return false} let mut seen:Vec<&[usize]>=vec![];let mut values=vec![];
 for (i,s) in t.iter().enumerate(){
  if s.sequence!=i || s.depth!=s.frame_ids.len() || s.frame_handles.len()!=s.depth || s.frame_roots.len()!=s.depth || s.cleanup_ids.len()!=s.depth || s.resume_ids.len()!=s.depth{return false}
  if s.terminal.is_some()!=(i+1==t.len()) || s.resource_failure.is_some(){return false}
  if seen.last().copied()!=Some(s.frame_ids.as_slice()){seen.push(&s.frame_ids)}
  if let Some((from,to,_,_,v))=s.return_transfer{if s.frame_ids.as_slice()!=[to,from] || s.pending{return false} values.push(v);}
 }
 let last=t.last().unwrap(); seen.as_slice()==path && last.terminal==Some(terminal) && !last.pending && values==transfer.into_iter().collect::<Vec<_>>()
}
fn fixture(src:&str,path:&[&[usize]],terminal:PanicState,value:Option<Value>,output:&[u8],error:Option<&str>){let(m,t,o,e)=run(src);assert_eq!(e,error);assert_eq!(o,output);assert!(check(&t,path,terminal,value));tac_check(&m,&t,&o,20_000_000).unwrap();}
const CALL:&[&[usize]]=&[&[0],&[0,1],&[0],&[]];
#[test]fn normal(){fixture(NORMAL,CALL,PanicState::Finished,Some(Value::Int(42)),b"42\n",None);}
#[test]fn panic_edge(){fixture(PANIC,&[&[0],&[0,1],&[]],PanicState::Unhandled,None,b"",Some("RUN006"));}
#[test]fn nested(){fixture(NESTED,CALL,PanicState::Unhandled,None,b"2\n1\n",Some("RUN006"));}
#[test]fn abort(){fixture(ABORT,&[&[0],&[]],PanicState::Aborted,None,b"",Some("RUN006"));}
#[test]fn coordinated_frame_mutation(){let(_,mut t,_,_)=run(NORMAL);for s in &mut t{for id in &mut s.frame_ids{*id+=10;}if let Some(e)=s.return_transfer.as_mut(){e.0+=10;e.1+=10;}}assert!(!check(&t,CALL,PanicState::Finished,Some(Value::Int(42))));}
#[test]fn transfer_mutation(){let(_,mut t,_,_)=run(NORMAL);t.iter_mut().find_map(|s|s.return_transfer.as_mut()).unwrap().4=Value::Int(43);assert!(!check(&t,CALL,PanicState::Finished,Some(Value::Int(42))));}
#[test]fn missing_terminal(){let(_,mut t,_,_)=run(NESTED);t.pop();assert!(!check(&t,CALL,PanicState::Unhandled,None));}
#[test]fn wrong_terminal(){let(_,mut t,_,_)=run(ABORT);t.last_mut().unwrap().terminal=Some(PanicState::Unhandled);assert!(!check(&t,&[&[0],&[]],PanicState::Aborted,None));}
