//! Diagnostic correspondence for scalar MIR, including bounded calls. No runtime changes.
use aiplus::{mir::{self, Mir, Block, Inst, Term, Value}, semantic::Type, exceptional_machine::{TraceStep,PanicState}};
#[derive(Debug, PartialEq, Eq)]
enum Reject { Unsupported, Invalid, Budget, Mismatch }
type R<T> = Result<T, Reject>;
struct Frame { id:usize, block:usize, ip:usize, slots:Vec<Option<Value>>, dest:Option<usize> }
fn frame(id:usize,block:usize,n:usize,dest:Option<usize>)->Frame { Frame{id,block,ip:0,slots:vec![None;n],dest} }
fn read(f:&Frame,s:usize)->R<Value>{f.slots.get(s).copied().flatten().ok_or(Reject::Invalid)}
fn write(f:&mut Frame,s:usize,v:Value)->R<()> {*f.slots.get_mut(s).ok_or(Reject::Invalid)?=Some(v);Ok(())}
fn audit(m:&Mir,t:&[TraceStep],out:&[u8],error:Option<&str>,limit:usize)->R<usize>{
    // Reject even unreachable unsupported instructions; never silently skip them.
    if !m.slots.iter().all(|x|matches!(x,Type::Int|Type::Bool)) || !m.blocks.iter().all(|b| {
        b.instructions.iter().all(|i|matches!(i,Inst::Const(_,Value::Int(_)|Value::Bool(_))|Inst::Copy(..)|Inst::Print(..)|Inst::Invoke(..)|Inst::Panic(..))) && matches!(b.term.as_ref(),Some(Term::Jump(..)|Term::Branch(..)|Term::Return|Term::ReturnValue(..)))
    }) {return Err(Reject::Unsupported)}
    mir::verify(m).map_err(|_|Reject::Invalid)?;
    let mut stack=vec![frame(0,0,m.slots.len(),None)];let mut next=1;let mut expected=String::new();let mut count=0;
    let terminal=loop {
        if count>=limit.min(100_000){return Err(Reject::Budget)}
        let s=t.get(count).ok_or(Reject::Mismatch)?;
        let ids:Vec<_>=stack.iter().map(|f|f.id).collect();
        let f=stack.last_mut().ok_or(Reject::Invalid)?;
        if s.sequence!=count||s.terminal.is_some()||s.block!=f.block||s.instruction!=f.ip||s.depth!=ids.len()||s.frame_ids!=ids||s.pending||!s.active.is_empty()||!s.continuations.is_empty()||!s.payload_values.is_empty()||s.resource_failure.is_some()||s.allocation_failure.is_some()||s.rollback.is_some()||!s.allocations.is_empty()||!s.allocation_attempts.is_empty()||!s.ownership_events.is_empty()||!s.resource_events.is_empty()||!s.lifecycle_events.is_empty()||!s.managed_slots.is_empty()||s.frame_handles.len()!=ids.len()||s.frame_handles.iter().any(|v|!v.is_empty())||s.frame_roots.len()!=ids.len()||s.frame_roots.iter().any(|v|!v.is_empty())||s.cleanup_ids.len()!=ids.len()||s.cleanup_ids.iter().any(|v|!v.is_empty())||s.resume_ids.len()!=ids.len()||s.resume_ids.iter().any(|v|!v.is_empty()){return Err(Reject::Mismatch)}
        // Safepoints are outside PCR's scalar control/value scope; do not certify them.
        count+=1;
        let b=m.blocks.get(f.block).ok_or(Reject::Invalid)?;
        let mut transfer=None;
        if let Some(i)=b.instructions.get(f.ip){
            f.ip+=1;
            match i {
                Inst::Const(d,v)=>write(f,*d,*v)?,
                Inst::Copy(d,a)=>{let v=read(f,*a)?;write(f,*d,v)?;},
                Inst::Print(a)=>match read(f,*a)?{Value::Int(v)=>expected.push_str(&format!("{v}\n")),Value::Bool(v)=>expected.push_str(&format!("{v}\n")),_=>return Err(Reject::Unsupported)},
                Inst::Invoke(d,target,args,_)=>{if ids.len()>=64{return Err(Reject::Unsupported)}let mut child=frame(next,*target,m.slots.len(),*d);next+=1;for (p,a) in args{write(&mut child,*p,read(f,*a)?)?;}stack.push(child);},
                Inst::Panic(_)=>{if s.return_transfer.is_some(){return Err(Reject::Mismatch)}break PanicState::Unhandled},
                _=>return Err(Reject::Unsupported),
            }
        }else{match b.term.as_ref().ok_or(Reject::Invalid)?{
            Term::Jump(n)=>{f.block=*n;f.ip=0;},
            Term::Branch(a,y,n)=>{f.block=match read(f,*a)?{Value::Bool(true)=>*y,Value::Bool(false)=>*n,_=>return Err(Reject::Invalid)};f.ip=0;},
            term @ (Term::Return|Term::ReturnValue(_))=>{
                let v=match term{Term::ReturnValue(a)=>Some(read(f,*a)?),_=>None};
                let child=stack.pop().ok_or(Reject::Invalid)?;
                if let Some(parent)=stack.last_mut(){match(child.dest,v){(Some(d),Some(v))=>{let before=*parent.slots.get(d).ok_or(Reject::Invalid)?;write(parent,d,v)?;transfer=Some((child.id,parent.id,d,before,v));},(None,None)=>{},_=>return Err(Reject::Invalid)}}else{if v.is_some()||s.return_transfer.is_some(){return Err(Reject::Mismatch)}break PanicState::Finished}
            },_=>return Err(Reject::Unsupported)
        }}
        if s.return_transfer!=transfer{return Err(Reject::Mismatch)}
    };
    let end=t.get(count).ok_or(Reject::Mismatch)?;
    if t.len()!=count+1||end.sequence!=count||end.terminal!=Some(terminal)||end.depth!=0||end.block!=0||end.instruction!=0||end.pending||!end.frame_ids.is_empty()||end.return_transfer.is_some()||!end.active.is_empty()||!end.continuations.is_empty()||!end.payload_values.is_empty()||end.resource_failure.is_some()||out!=expected.as_bytes()||error!=if terminal==PanicState::Unhandled{Some("RUN006")}else{None}{return Err(Reject::Mismatch)}
    Ok(count)
}
fn fixture(flag:bool,panic:bool)->Mir{Mir{slots:vec![Type::Int,Type::Int,Type::Bool],blocks:vec![
    Block{instructions:vec![Inst::Const(0,Value::Int(7)),Inst::Const(2,Value::Bool(flag))],term:Some(Term::Branch(2,1,2))},
    Block{instructions:vec![Inst::Invoke(Some(0),3,vec![(1,0)],(0,0)),Inst::Print(0)],term:Some(Term::Jump(4))},
    Block{instructions:vec![Inst::Copy(1,0),Inst::Print(1)],term:Some(Term::Jump(4))},
    Block{instructions:vec![Inst::Const(1,Value::Int(42))],term:Some(Term::ReturnValue(1))},
    Block{instructions:if panic{vec![Inst::Panic((0,0))]}else{vec![]},term:Some(Term::Return)}]}}
fn observed(m:&Mir)->(Vec<TraceStep>,Vec<u8>,Option<&'static str>){let mut t=vec![];let mut o=vec![];let e=mir::run_exceptional_trace(m,&mut o,&mut t).err().map(|e|e.code);(t,o,e)}
#[test]fn both_branches_and_panic(){for flag in [false,true]{for panic in [false,true]{let m=fixture(flag,panic);let(t,o,e)=observed(&m);assert!(audit(&m,&t,&o,e,100).is_ok());}} let mut m=fixture(true,false);m.blocks[3].instructions.clear();let(t,o,e)=observed(&m);assert_eq!(o,b"7\n");assert!(audit(&m,&t,&o,e,100).is_ok());}
#[test]fn exact_return_mutation(){let m=fixture(true,false);let(mut t,o,e)=observed(&m);let s=t.iter_mut().find(|s|s.return_transfer.is_some()).unwrap();s.return_transfer.as_mut().unwrap().4=Value::Int(43);assert_eq!(audit(&m,&t,&o,e,100),Err(Reject::Mismatch));}
#[test]fn old_destination_mutation(){let m=fixture(true,false);let(mut t,o,e)=observed(&m);t.iter_mut().find(|s|s.return_transfer.is_some()).unwrap().return_transfer.as_mut().unwrap().3=Some(Value::Int(8));assert_eq!(audit(&m,&t,&o,e,100),Err(Reject::Mismatch));}
#[test]fn branch_mutation(){let m=fixture(false,false);let(mut t,o,e)=observed(&m);t[3].block=1;assert_eq!(audit(&m,&t,&o,e,100),Err(Reject::Mismatch));}
#[test]fn output_mutation(){let m=fixture(true,false);let(t,_,e)=observed(&m);assert_eq!(audit(&m,&t,b"43\n",e,100),Err(Reject::Mismatch));}
#[test]fn truncated_trace(){let m=fixture(true,false);let(mut t,o,e)=observed(&m);t.pop();assert_eq!(audit(&m,&t,&o,e,100),Err(Reject::Mismatch));}
#[test]fn frame_identity_mutation(){let m=fixture(true,false);let(mut t,o,e)=observed(&m);t.iter_mut().find(|s|s.depth==2).unwrap().frame_ids[1]=99;assert_eq!(audit(&m,&t,&o,e,100),Err(Reject::Mismatch));}
#[test]fn budget_exhaustion(){let m=fixture(true,false);let(t,o,e)=observed(&m);assert_eq!(audit(&m,&t,&o,e,1),Err(Reject::Budget));}
#[test]fn unsupported_rejected(){let mut m=fixture(true,false);m.blocks[2].instructions.push(Inst::Assert(2,(0,0)));assert_eq!(audit(&m,&[],b"",None,100),Err(Reject::Unsupported));}
#[test]fn terminal_mutation(){let m=fixture(true,true);let(mut t,o,e)=observed(&m);t.last_mut().unwrap().terminal=Some(PanicState::Finished);assert_eq!(audit(&m,&t,&o,e,100),Err(Reject::Mismatch));}
