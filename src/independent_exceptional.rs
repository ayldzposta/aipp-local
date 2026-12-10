//! Concrete, bounded semantic oracle. No production execution or replay calls.
use crate::{Diagnostic,mir::{Mir,Inst,Term,Value,CleanupReason},exceptional_machine::{TraceStep,PanicState}};
use std::{rc::Rc,collections::HashMap};
impl V { fn key(&self)->Option<usize>{match self{Self::Text(x)=>Some(Rc::as_ptr(x) as usize),Self::List(x)=>Some(Rc::as_ptr(x) as usize),Self::Wrap(x)=>Some(Rc::as_ptr(x) as usize),_=>None}} fn edges(&self)->Vec<usize>{match self{Self::List(x)=>x.iter().filter_map(V::key).collect(),Self::Wrap(x)=>x.1.iter().filter_map(V::key).collect(),_=>vec![]}} fn minimum_payload(&self)->usize{match self{Self::Text(x)=>x.len(),Self::List(x)=>if x.len()==1 {0} else {x.len()*std::mem::size_of::<Value>()},Self::Wrap(x)=>x.0.len(),_=>0}} }
#[derive(Clone,Debug)]
enum V { Int(i64), Bool(bool), Text(Rc<String>), List(Rc<Vec<V>>), Wrap(Rc<(String,Option<V>)>) }
struct Frame { registrations:Vec<usize>, running:Vec<usize>, id:usize, pc:usize, ip:usize, slots:Vec<Option<V>>, dest:Option<usize>, active:Vec<usize>, resumes:Vec<(usize,CleanupReason,Option<(usize,usize)>)> }
impl Frame {
 fn new(pc:usize,n:usize,dest:Option<usize>)->Self {Self{registrations:vec![],running:vec![],id:0,pc,ip:0,slots:vec![None;n],dest,active:vec![],resumes:vec![]}}
 fn get(&self,s:usize)->Result<V,Diagnostic>{self.slots.get(s).and_then(|v|v.clone()).ok_or_else(invalid)}
}
#[derive(Debug,PartialEq,Eq)]
pub struct Step {pub(crate) return_transfer:Option<(usize,usize,usize,Prior,Prior)>,pub(crate) cleanup_ids:Vec<Vec<usize>>,pub(crate) resume_ids:Vec<Vec<usize>>,pub(crate) payloads:Vec<(usize,usize,usize,Prior)>,pub frame_ids:Vec<usize>,pub block:usize,pub instruction:usize,pub depth:usize,pub pending:bool,pub active:Vec<usize>,pub continuations:Vec<(usize,CleanupReason)>}
#[derive(Debug)]
pub struct ObjectEvent {pub id:usize,pub edges:Vec<usize>,pub minimum_payload:usize}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum Prior { Empty, Int(i64), Bool(bool), Object(usize) }
#[derive(Debug)]
pub struct Outcome {pub(crate) prior:Option<Prior>,pub kinds:Vec<Vec<Vec<u8>>>,pub objects:Vec<Vec<(usize,usize,usize)>>,pub allocations:Vec<Option<ObjectEvent>>,pub output:String,pub terminal:PanicState,pub steps:Vec<Step>}
fn record_object(v:V,ids:&mut HashMap<usize,(usize,V)>,events:&mut [Option<ObjectEvent>],fuel:&mut usize)->Result<(),Diagnostic>{let k=v.key().ok_or_else(invalid)?;let id=ids.len();let edges=v.edges().iter().map(|k|ids.get(k).map(|x|x.0).ok_or_else(invalid)).collect::<Result<Vec<_>,_>>()?;charge(fuel,1+edges.len())?;let minimum_payload=v.minimum_payload();if ids.insert(k,(id,v)).is_some(){return Err(invalid())}*events.last_mut().ok_or_else(invalid)?=Some(ObjectEvent{id,edges,minimum_payload});Ok(())}
fn invalid()->Diagnostic{Diagnostic{code:"MIR002",start:0,end:0,message:"unsupported or inconsistent independent exceptional semantics"}}
fn charge(f:&mut usize,n:usize)->Result<(),Diagnostic>{*f=f.checked_sub(n).ok_or(Diagnostic{code:"SRA001",start:0,end:0,message:"independent oracle fuel exhausted"})?;Ok(())}
fn binary(op:&str,a:V,b:V)->Result<Option<V>,Diagnostic>{Ok(match(a,b){
 (V::Int(a),V::Int(b))=>match op{"+"=>a.checked_add(b).map(V::Int),"-"=>a.checked_sub(b).map(V::Int),"*"=>a.checked_mul(b).map(V::Int),"/"=>a.checked_div(b).map(V::Int),"%"=>a.checked_rem(b).map(V::Int),"<"=>Some(V::Bool(a<b)),"<="=>Some(V::Bool(a<=b)),">"=>Some(V::Bool(a>b)),">="=>Some(V::Bool(a>=b)),"=="=>Some(V::Bool(a==b)),"!="=>Some(V::Bool(a!=b)),_=>return Err(invalid())},
 (V::Bool(a),V::Bool(b))=>Some(V::Bool(match op{"=="=>a==b,"!="=>a!=b,_=>return Err(invalid())})),_=>return Err(invalid())})}
fn unwind(stack:&mut Vec<Frame>)->Result<bool,Diagnostic>{while let Some(f)=stack.last_mut(){f.resumes.clear();f.running.clear();if let Some(t)=f.active.pop(){f.running.push(f.registrations.pop().ok_or_else(invalid)?);f.resumes.push((t,CleanupReason::Unwind,None));f.pc=t;f.ip=0;return Ok(true)}stack.pop();}Ok(false)}
pub fn run(m:&Mir,mut fuel:usize)->Result<Outcome,Diagnostic>{run_budget(m,&mut fuel)}
pub(crate) fn run_budget(m:&Mir,fuel:&mut usize)->Result<Outcome,Diagnostic>{
 run_inner(m,fuel,None,None)
}
pub(crate) fn run_prefix(m:&Mir,fuel:&mut usize,last:usize)->Result<Outcome,Diagnostic>{run_inner(m,fuel,Some(last),None)}
pub(crate) fn run_historical_prefix(m:&Mir,fuel:&mut usize,last:usize,hook:&mut PredictionHook<'_>)->Result<Outcome,Diagnostic>{run_inner(m,fuel,Some(last),Some(hook))}
type PredictionHook<'a> = dyn FnMut(usize,&Step,&[(usize,usize,usize)],&[usize],&mut Vec<usize>,&mut Vec<usize>,&mut usize)->Result<bool,Diagnostic> + 'a;
pub(crate) fn run_predict(m:&Mir,fuel:&mut usize,hook:&mut PredictionHook<'_>)->Result<Outcome,Diagnostic>{run_inner(m,fuel,None,Some(hook))}
fn run_inner(m:&Mir,fuel:&mut usize,stop:Option<usize>,mut hook:Option<&mut PredictionHook<'_>>)->Result<Outcome,Diagnostic>{
 crate::mir::verify_with_budget(m,fuel)?;
 let mut stack=vec![Frame::new(0,m.slots.len(),None)];let mut pending=false;let mut output=String::new();let mut steps=vec![];let mut objects=vec![];let mut kinds=vec![];let mut allocations=vec![];let mut identities:HashMap<usize,(usize,V)>=HashMap::new();
 let mut next_registration=0usize;let mut next_frame=1usize;let mut prior=None;let terminal=loop{
  let depth=stack.len();
  let mut snapshot=vec![];
  for (level,frame) in stack.iter().enumerate(){charge(fuel,frame.slots.len())?;for (slot,v) in frame.slots.iter().enumerate(){if let Some(v)=v{if let Some(k)=v.key(){let id=identities.get(&k).ok_or_else(invalid)?.0;snapshot.push((level,slot,id));}}}}
  kinds.push(stack.iter().map(|f|f.slots.iter().map(|v|match v{None=>1,Some(v) if v.key().is_some()=>4,_=>2}).collect()).collect());objects.push(snapshot);allocations.push(None);
  charge(fuel,depth)?;let frame_ids:Vec<_>=stack.iter().map(|f|f.id).collect();
  let mut payloads=vec![];
  for frame in &stack {charge(fuel,frame.resumes.len())?;for (ordinal,(_,reason,_)) in frame.resumes.iter().enumerate(){
   if let CleanupReason::Return(Some(slot))|CleanupReason::ResultPropagation(slot)=*reason {
    let value=match frame.get(slot)?{V::Int(x)=>Prior::Int(x),V::Bool(x)=>Prior::Bool(x),v=>Prior::Object(identities.get(&v.key().ok_or_else(invalid)?).ok_or_else(invalid)?.0)};
    payloads.push((frame.id,*frame.running.get(ordinal).ok_or_else(invalid)?,slot,value));
   }
  }}
  let mut cleanup_ids=vec![];let mut resume_ids=vec![];for frame in &stack {charge(fuel,1+frame.registrations.len()+frame.running.len())?;cleanup_ids.push(frame.registrations.clone());resume_ids.push(frame.running.clone());}
  let f=stack.last_mut().ok_or_else(invalid)?;
  charge(fuel,1+f.active.len()+f.resumes.len())?;
  steps.push(Step{return_transfer:None,cleanup_ids,resume_ids,payloads,frame_ids:frame_ids.clone(),block:f.pc,instruction:f.ip,depth,pending,active:f.active.clone(),continuations:f.resumes.iter().map(|(t,r,_)|(*t,*r)).collect()});
  let mut prune=vec![];let mut suspend_prune=vec![];
  if let Some(h)=hook.as_mut(){if h(steps.len()-1,steps.last().unwrap(),objects.last().unwrap(),&frame_ids,&mut prune,&mut suspend_prune,fuel)?{break PanicState::Aborted}}
  for slot in prune{f.slots[slot]=None;}
  let b=&m.blocks[f.pc];let mut raised=false;let mut resume_unwind=false;
  if let Some(i)=b.instructions.get(f.ip){
   if stop==Some(steps.len()-1){
    if !matches!(i,Inst::Text(..)|Inst::List(..)|Inst::Wrap(..)){return Err(invalid())}
    let d=crate::mir::operands(i).1.ok_or_else(invalid)?;
    prior=Some(match &f.slots[d]{None=>Prior::Empty,Some(V::Int(x))=>Prior::Int(*x),Some(V::Bool(x))=>Prior::Bool(*x),Some(v)=>Prior::Object(identities.get(&v.key().ok_or_else(invalid)?).ok_or_else(invalid)?.0)});
   }
   f.ip+=1;match i{
   Inst::Const(d,Value::Int(v))=>f.slots[*d]=Some(V::Int(*v)),Inst::Const(d,Value::Bool(v))=>f.slots[*d]=Some(V::Bool(*v)),
   Inst::Text(d,s)=>{charge(fuel,s.len())?;f.slots[*d]=Some(V::Text(Rc::new(s.clone())));record_object(f.get(*d)?,&mut identities,&mut allocations,fuel)?;},
   Inst::Copy(d,a)=>{let v=f.get(*a)?;f.slots[*d]=Some(v);},
   Inst::Binary(d,op,a,b)|Inst::BinaryAt(d,op,a,b,_)=>{match binary(op,f.get(*a)?,f.get(*b)?)?{Some(v)=>f.slots[*d]=Some(v),None=>raised=true}},
   Inst::Print(a)=>{let s=match f.get(*a)?{V::Int(v)=>v.to_string(),V::Bool(v)=>v.to_string(),V::Text(v)=>v.to_string(),_=>return Err(invalid())};charge(fuel,s.len()+1)?;output.push_str(&s);output.push('\n');},
   Inst::Invoke(d,target,args,_)=>{if depth>=64{return Err(invalid())}charge(fuel,m.slots.len()+args.len())?;let mut child=Frame::new(*target,m.slots.len(),*d);for(p,a)in args{child.slots[*p]=Some(f.get(*a)?);}for slot in suspend_prune{f.slots[slot]=None;}child.id=next_frame;next_frame+=1;stack.push(child);},
   Inst::PushCleanup(t)=>{f.active.push(*t);f.registrations.push(next_registration);next_registration+=1;},
   Inst::RunCleanup(t)|Inst::RunCleanupExit(t,_)=>{if f.active.pop()!=Some(*t){return Err(invalid())}f.running.push(f.registrations.pop().ok_or_else(invalid)?);let r=match i{Inst::RunCleanupExit(_,r)=>*r,_=>CleanupReason::Normal};f.resumes.push((*t,r,Some((f.pc,f.ip))));f.pc=*t;f.ip=0;},
   Inst::Panic(_)=>raised=true,Inst::Assert(a,_)=>match f.get(*a)?{V::Bool(v)=>raised=!v,_=>return Err(invalid())},
   Inst::List(d,args)=>{charge(fuel,args.len())?;let v=args.iter().map(|a|f.get(*a)).collect::<Result<Vec<_>,_>>()?;f.slots[*d]=Some(V::List(Rc::new(v)));record_object(f.get(*d)?,&mut identities,&mut allocations,fuel)?;},
   Inst::Index(d,a,b,_)=>{let (V::List(v),V::Int(i))=(f.get(*a)?,f.get(*b)?)else{return Err(invalid())};if let Some(x)=usize::try_from(i).ok().and_then(|i|v.get(i)){f.slots[*d]=Some(x.clone())}else{raised=true}},
   Inst::Wrap(d,k,a)=>{let v=a.map(|a|f.get(a)).transpose()?;f.slots[*d]=Some(V::Wrap(Rc::new((k.clone(),v))));record_object(f.get(*d)?,&mut identities,&mut allocations,fuel)?;},
   Inst::IsOk(d,a)|Inst::IsSome(d,a)=>{let V::Wrap(v)=f.get(*a)? else{return Err(invalid())};let yes=if matches!(i,Inst::IsOk(..)){v.0=="Ok"}else{v.0=="Some"};f.slots[*d]=Some(V::Bool(yes));},
   Inst::ResultValue(d,a,_)|Inst::Unwrap(d,a)=>{let V::Wrap(v)=f.get(*a)? else{return Err(invalid())};let tag=match i{Inst::ResultValue(_,_,true)=>"Ok",Inst::ResultValue(_,_,false)=>"Err",_=>"Some"};if v.0!=tag{return Err(invalid())}f.slots[*d]=Some(v.1.clone().ok_or_else(invalid)?);},
   Inst::Layout(..)=>{},_=>return Err(Diagnostic{code:"MIR001",start:0,end:0,message:"unsupported independent instruction"})
  }
  }else{match b.term.as_ref().ok_or_else(invalid)?{
   Term::Jump(t)=>{f.pc=*t;f.ip=0;},Term::Branch(a,t,n)=>{let V::Bool(v)=f.get(*a)? else{return Err(invalid())};f.pc=if v{*t}else{*n};f.ip=0;},
   Term::CleanupEnd=>{f.running.pop().ok_or_else(invalid)?;let (_,reason,site)=f.resumes.pop().ok_or_else(invalid)?;match(reason,site){(CleanupReason::Unwind,None) if pending=>resume_unwind=true,(_,Some((pc,ip)))=>{f.pc=pc;f.ip=ip;},_=>return Err(invalid())}},
   term @ (Term::Return|Term::ReturnValue(_))=>{let v=match term{Term::ReturnValue(a)=>Some(f.get(*a)?),_=>None};let d=f.dest;let source_id=f.id;stack.pop();if let Some(parent)=stack.last_mut(){match(d,v){(Some(d),Some(v))=>{charge(fuel,1)?;let prior=|v:Option<&V>|->Result<Prior,Diagnostic>{Ok(match v{None=>Prior::Empty,Some(V::Int(x))=>Prior::Int(*x),Some(V::Bool(x))=>Prior::Bool(*x),Some(v)=>Prior::Object(identities.get(&v.key().ok_or_else(invalid)?).ok_or_else(invalid)?.0)})};let before=prior(parent.slots[d].as_ref())?;let after=prior(Some(&v))?;parent.slots[d]=Some(v);steps.last_mut().ok_or_else(invalid)?.return_transfer=Some((source_id,parent.id,d,before,after));},(None,None)=>{},_=>return Err(invalid())}}else if !pending{break PanicState::Finished}else{resume_unwind=true}}
  }}
  if stop==Some(steps.len()-1){if prior.is_none()||allocations.last().and_then(Option::as_ref).is_none(){return Err(invalid())}break PanicState::Aborted}
  if raised{if pending{break PanicState::Aborted}pending=true;resume_unwind=true;}
  if resume_unwind&&!unwind(&mut stack)?{break PanicState::Unhandled}
 };
 Ok(Outcome{prior,output,terminal,steps,objects,allocations,kinds})
}
/// Compare concrete branch choices, cleanup contexts, terminal and output.
pub fn audit(m:&Mir,t:&[TraceStep],output:&[u8],fuel:usize)->Result<Outcome,Diagnostic>{let r=run(m,fuel)?;compare(&r,t,output)?;Ok(r)}
pub(crate) fn compare(r:&Outcome,t:&[TraceStep],output:&[u8])->Result<(),Diagnostic>{if t.len()!=r.steps.len()+1||output!=r.output.as_bytes(){return Err(invalid())}for(i,(a,b))in r.steps.iter().zip(t).enumerate(){if b.sequence!=i||b.terminal.is_some()||a.block!=b.block||a.instruction!=b.instruction||a.depth!=b.depth||a.pending!=b.pending||a.active!=b.active||a.continuations!=b.continuations{return Err(invalid())}}let end=t.last().ok_or_else(invalid)?;if end.terminal!=Some(r.terminal)||end.sequence!=r.steps.len()||end.depth!=0{return Err(invalid())}Ok(())}
