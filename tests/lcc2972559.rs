//! Bounded lifecycle composition: exact fixture histories plus existing independent replay.
use aiplus::{mir, cleanup_audit::{self,Lifecycle as L}, exceptional_machine::{TraceStep,PanicState}};
use std::collections::BTreeMap;
const LIMIT:usize=2_000_000;
fn composition(t:&[TraceStep])->Result<Vec<L>, &'static str>{
 let mut states:Vec<(usize,usize,L)>=vec![];
 let mut active:BTreeMap<usize,Vec<usize>>=BTreeMap::new();
 let mut running=active.clone();
 for (seq,s) in t.iter().enumerate(){
  if s.sequence!=seq || s.resource_failure.is_some() || s.depth!=s.frame_ids.len() || s.cleanup_ids.len()!=s.depth || s.resume_ids.len()!=s.depth{return Err("shape")}
  if s.terminal.is_some() && (seq+1!=t.len() || s.depth!=0 || !s.lifecycle_events.is_empty()){return Err("terminal")}
  for (&f, (a,r)) in s.frame_ids.iter().zip(s.cleanup_ids.iter().zip(&s.resume_ids)){
   if active.get(&f).map(Vec::as_slice).unwrap_or(&[])!=a.as_slice() || running.get(&f).map(Vec::as_slice).unwrap_or(&[])!=r.as_slice(){return Err("snapshot")}
  }
  for (&f,ids) in active.iter().chain(running.iter()){if !ids.is_empty()&&!s.frame_ids.contains(&f){return Err("retired live frame")}}
  for (ordinal,e) in s.lifecycle_events.iter().enumerate(){
   let v=&e.event;let f=e.frame;let id=e.registration;
   if e.ordinal!=ordinal||v.sequence!=seq||v.site.block!=s.block||v.site.instruction!=s.instruction||!s.frame_ids.contains(&f){return Err("provenance")}
   if v.to==L::Registered{
    if id!=states.len()||v.from.is_some()||v.reason.is_some()||s.frame_ids.last()!=Some(&f){return Err("registration")}
    states.push((f,e.cleanup,L::Registered));active.entry(f).or_default().push(id);continue
   }
   let x=states.get_mut(id).ok_or("unknown id")?;
   if x.0!=f||x.1!=e.cleanup||v.from!=Some(x.2){return Err("identity")}
   match (x.2,v.to){
    (L::Registered,L::Executing)=>{if active.entry(f).or_default().pop()!=Some(id)||v.reason.is_none(){return Err("dispatch")};running.entry(f).or_default().push(id);},
    (L::Executing,L::Completed)=>{if running.entry(f).or_default().pop()!=Some(id)||v.reason.is_none(){return Err("completion")}},
    (L::Executing,L::Interrupted|L::Aborted)|(L::Registered,L::Aborted)=>{
     if v.reason.is_some(){return Err("reason")};let ids=if x.2==L::Registered{active.entry(f).or_default()}else{running.entry(f).or_default()};let pos=ids.iter().position(|&i|i==id).ok_or("missing live id")?;ids.remove(pos);
    },_=>return Err("transition")
   }x.2=v.to;
  }
 }
 if !matches!(t.last().and_then(|s|s.terminal),Some(PanicState::Finished|PanicState::Unhandled|PanicState::Aborted))||states.iter().any(|x|matches!(x.2,L::Registered|L::Executing)){return Err("conservation")}
 Ok(states.into_iter().map(|x|x.2).collect())
}
fn fixture(source:&str,output:&[u8],error:Option<&str>,terminal:PanicState)->(mir::Mir,Vec<TraceStep>,Vec<u8>){
 let m=mir::lower(source.as_bytes()).unwrap();let mut t=vec![];let mut o=vec![];
 let e=mir::run_exceptional_trace(&m,&mut o,&mut t).err().map(|e|e.code);
 assert_eq!(e,error);assert_eq!(o,output);assert_eq!(t.last().unwrap().terminal,Some(terminal));
 cleanup_audit::dlc_check(&m,&t,&o,LIMIT).unwrap();composition(&t).unwrap();(m,t,o)
}
const NEST:&str="fn f(){defer{print(2)};defer{print(3)};panic(\"first\")}\nfn main(){defer{print(1)};f()}";
fn nested()->(mir::Mir,Vec<TraceStep>,Vec<u8>){fixture(NEST,b"3\n2\n1\n",Some("RUN006"),PanicState::Unhandled)}
fn dispatch(t:&[TraceStep])->Vec<usize>{t.iter().flat_map(|s|s.lifecycle_events.iter()).filter(|e|e.event.to==L::Executing).map(|e|e.registration).collect()}
#[test]fn nested_unwind_order(){let(_,t,_)=nested();assert_eq!(dispatch(&t),vec![2,1,0]);assert_eq!(composition(&t).unwrap(),vec![L::Completed;3]);}
#[test]fn nested_abort_conservation(){let(_,t,_)=fixture("fn f(){defer{print(2)};defer{panic(\"second\")};panic(\"first\")}\nfn main(){defer{print(1)};f()}",b"",Some("RUN006"),PanicState::Aborted);assert_eq!(dispatch(&t),vec![2]);assert_eq!(composition(&t).unwrap(),vec![L::Aborted;3]);}
#[test]fn recursive_return_order(){let(_,t,_)=fixture("fn f(n:Int,a:List[Int])->List[Int]{defer{print(n)};if n>0{return f(n-1,a)};return a}\nfn main(){let a=[42];let b=f(2,a);print(b[0])}",b"0\n1\n2\n42\n",None,PanicState::Finished);assert_eq!(dispatch(&t),vec![2,1,0]);assert_eq!(composition(&t).unwrap(),vec![L::Completed;3]);}
#[test]fn normal_nested_order(){let(_,t,_)=fixture("fn f(){defer{print(2)};defer{print(3)}}\nfn main(){defer{print(1)};f()}",b"3\n2\n1\n",None,PanicState::Finished);assert_eq!(dispatch(&t),vec![2,1,0]);}
#[test]fn interruption(){let(_,t,_)=fixture("fn f()->Int{defer{print(1)};defer{panic(\"x\")};return 42}\nfn main(){defer{print(9)};print(f())}",b"1\n9\n",Some("RUN006"),PanicState::Unhandled);assert_eq!(composition(&t).unwrap(),vec![L::Completed,L::Completed,L::Interrupted]);}
#[test]fn missing_terminal(){let(_,mut t,_)=nested();t.pop();assert!(composition(&t).is_err());}
#[test]fn duplicate_registration(){let(_,mut t,_)=nested();let s=t.iter_mut().find(|s|!s.lifecycle_events.is_empty()).unwrap();let mut e=s.lifecycle_events[0].clone();e.ordinal=s.lifecycle_events.len();s.lifecycle_events.push(e);assert!(composition(&t).is_err());}
#[test]fn wrong_dispatch_identity(){let(_,mut t,_)=nested();let e=t.iter_mut().flat_map(|s|s.lifecycle_events.iter_mut()).find(|e|e.event.to==L::Executing).unwrap();e.registration=1;assert!(composition(&t).is_err());}
#[test]fn missing_completion(){let(_,mut t,_)=nested();let s=t.iter_mut().find(|s|s.lifecycle_events.iter().any(|e|e.event.to==L::Completed)).unwrap();s.lifecycle_events.retain(|e|e.event.to!=L::Completed);assert!(composition(&t).is_err());}
#[test]fn wrong_reason(){let(m,mut t,o)=nested();let e=t.iter_mut().flat_map(|s|s.lifecycle_events.iter_mut()).find(|e|e.event.to==L::Executing).unwrap();e.event.reason=Some(mir::CleanupReason::Normal);assert!(cleanup_audit::dlc_check(&m,&t,&o,LIMIT).is_err());}
#[test]fn wrong_frame(){let(_,mut t,_)=nested();let e=t.iter_mut().flat_map(|s|s.lifecycle_events.iter_mut()).find(|e|e.event.to==L::Executing).unwrap();e.frame=0;assert!(composition(&t).is_err());}
#[test]fn budget_and_output(){let(m,t,o)=nested();assert!(cleanup_audit::dlc_check(&m,&t,&o,1).is_err());assert!(cleanup_audit::dlc_check(&m,&t,b"2\n3\n1\n",LIMIT).is_err());}
