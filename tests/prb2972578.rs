//! PRB bounded normal scalar control projection; scalar slots are independently replayed, not observed.
use aiplus::{mir::{self, Mir, Block, Inst, Term, Value}, semantic::Type, exceptional_machine::{TraceStep,PanicState}};
#[derive(Debug, PartialEq, Eq)]
enum Reject { Unsupported, Invalid, Budget, Mismatch }
type R<T> = Result<T, Reject>;
struct Frame { id:usize, block:usize, ip:usize, slots:Vec<Option<Value>>, dest:Option<usize> }
fn frame(id:usize,block:usize,n:usize,dest:Option<usize>)->Frame { Frame{id,block,ip:0,slots:vec![None;n],dest} }
fn read(f:&Frame,s:usize)->R<Value>{f.slots.get(s).copied().flatten().ok_or(Reject::Invalid)}
fn write(f:&mut Frame,s:usize,v:Value)->R<()> {*f.slots.get_mut(s).ok_or(Reject::Invalid)?=Some(v);Ok(())}
#[derive(Debug,PartialEq,Eq)]
struct Projection { block:usize, ip:usize, frames:Vec<usize> }
fn project(s:&TraceStep)->Projection { Projection{block:s.block,ip:s.instruction,frames:s.frame_ids.clone()} }
fn audit(m:&Mir,t:&[TraceStep],out:&[u8],error:Option<&str>,limit:usize)->R<usize>{
    // Reject even unreachable unsupported instructions; never silently skip them.
    if !m.slots.iter().all(|x|matches!(x,Type::Int|Type::Bool|Type::Unit)) || !m.blocks.iter().all(|b| {
        b.instructions.iter().all(|i|matches!(i,Inst::Const(_,Value::Int(_)|Value::Bool(_))|Inst::Copy(..)|Inst::Print(..)|Inst::Invoke(..)) || matches!(i,Inst::Binary(_,op,_,_)|Inst::BinaryAt(_,op,_,_,_) if op=="-" || op==">")) && matches!(b.term.as_ref(),Some(Term::Jump(..)|Term::Branch(..)|Term::Return|Term::ReturnValue(..)))
    }) {return Err(Reject::Unsupported)}
    mir::verify(m).map_err(|_|Reject::Invalid)?;
    let mut stack=vec![frame(0,0,m.slots.len(),None)];let mut next=1;let mut expected=String::new();let mut count=0;
    let terminal=loop {
        if count>=limit.min(100_000){return Err(Reject::Budget)}
        let s=t.get(count).ok_or(Reject::Mismatch)?;
        let ids:Vec<_>=stack.iter().map(|f|f.id).collect();
        let f=stack.last_mut().ok_or(Reject::Invalid)?;
        if s.sequence!=count||s.terminal.is_some()||project(s)!=(Projection{block:f.block,ip:f.ip,frames:ids.clone()})||s.depth!=ids.len()||s.pending||!s.active.is_empty()||!s.continuations.is_empty()||!s.payload_values.is_empty()||s.resource_failure.is_some()||s.allocation_failure.is_some()||s.rollback.is_some()||!s.allocations.is_empty()||!s.allocation_attempts.is_empty()||!s.ownership_events.is_empty()||!s.resource_events.is_empty()||!s.lifecycle_events.is_empty()||!s.managed_slots.is_empty()||s.frame_handles.len()!=ids.len()||s.frame_handles.iter().any(|v|!v.is_empty())||s.frame_roots.len()!=ids.len()||s.frame_roots.iter().any(|v|!v.is_empty())||s.cleanup_ids.len()!=ids.len()||s.cleanup_ids.iter().any(|v|!v.is_empty())||s.resume_ids.len()!=ids.len()||s.resume_ids.iter().any(|v|!v.is_empty()){return Err(Reject::Mismatch)}
        // Safepoints are outside PCR's scalar control/value scope; do not certify them.
        count+=1;
        let b=m.blocks.get(f.block).ok_or(Reject::Invalid)?;
        let mut transfer=None;
        if let Some(i)=b.instructions.get(f.ip){
            f.ip+=1;
            match i {
                Inst::Const(d,v)=>write(f,*d,*v)?,
                Inst::Copy(d,a)=>{let v=read(f,*a)?;write(f,*d,v)?;},
                Inst::Binary(d,op,a,b)|Inst::BinaryAt(d,op,a,b,_)=>{let (Value::Int(x),Value::Int(y))=(read(f,*a)?,read(f,*b)?) else{return Err(Reject::Unsupported)};let v=match op.as_str(){"-"=>Value::Int(x.checked_sub(y).ok_or(Reject::Invalid)?),">"=>Value::Bool(x>y),_=>return Err(Reject::Unsupported)};write(f,*d,v)?;},
                Inst::Print(a)=>match read(f,*a)?{Value::Int(v)=>expected.push_str(&format!("{v}\n")),Value::Bool(v)=>expected.push_str(&format!("{v}\n")),_=>return Err(Reject::Unsupported)},
                Inst::Invoke(d,target,args,_)=>{if ids.len()>=64{return Err(Reject::Unsupported)}let mut child=frame(next,*target,m.slots.len(),*d);next+=1;for (p,a) in args{write(&mut child,*p,read(f,*a)?)?;}stack.push(child);},
                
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
    if t.len()!=count+1||end.sequence!=count||end.terminal!=Some(terminal)||end.depth!=0||end.block!=0||end.instruction!=0||end.pending||!end.frame_ids.is_empty()||end.return_transfer.is_some()||!end.active.is_empty()||!end.continuations.is_empty()||!end.payload_values.is_empty()||end.resource_failure.is_some()||!end.frame_roots.is_empty()||!end.frame_handles.is_empty()||!end.cleanup_ids.is_empty()||!end.resume_ids.is_empty()||!end.managed_slots.is_empty()||!end.allocations.is_empty()||!end.allocation_attempts.is_empty()||end.allocation_failure.is_some()||end.rollback.is_some()||!end.resource_events.is_empty()||!end.ownership_events.is_empty()||!end.lifecycle_events.is_empty()||out!=expected.as_bytes()||error!=if terminal==PanicState::Unhandled{Some("RUN006")}else{None}{return Err(Reject::Mismatch)}
    Ok(count)
}
fn observed(m:&Mir)->(Vec<TraceStep>,Vec<u8>,Option<&'static str>){let mut t=vec![];let mut o=vec![];let e=mir::run_exceptional_trace(m,&mut o,&mut t).err().map(|e|e.code);(t,o,e)}
fn countdown(n:i64)->Mir{Mir{slots:vec![Type::Int,Type::Int,Type::Int,Type::Bool],blocks:vec![
 Block{instructions:vec![Inst::Const(0,Value::Int(n)),Inst::Const(1,Value::Int(1)),Inst::Const(2,Value::Int(0))],term:Some(Term::Jump(1))},
 Block{instructions:vec![Inst::Binary(3,">".into(),0,2)],term:Some(Term::Branch(3,2,3))},
 Block{instructions:vec![Inst::Print(0),Inst::Binary(0,"-".into(),0,1)],term:Some(Term::Jump(1))},
 Block{instructions:vec![],term:Some(Term::Return)}]}}

fn check(m:&Mir){let(t,o,e)=observed(m);assert_eq!(e,None);assert_eq!(audit(m,&t,&o,e,1000),Ok(t.len()-1));}
#[test]fn initial_and_scalar(){for n in 0..32{check(&countdown(n));}}
#[test]fn branch_paths(){check(&countdown(0));check(&countdown(1));}
fn recursive()->Mir{mir::lower(b"fn f(n:Int)->Int{if n>0{return f(n-1)};return n}\nfn main(){print(f(8))}").unwrap()}
#[test]fn frame_creation(){let m=recursive();check(&m);let(t,_,_)=observed(&m);assert_eq!(t.iter().map(|s|s.depth).max(),Some(10));}
#[test]fn return_transfer(){let m=recursive();let(t,o,e)=observed(&m);assert_eq!(o,b"0\n");assert!(t.iter().any(|s|s.return_transfer.is_some()));assert!(audit(&m,&t,&o,e,1000).is_ok());}
#[test]fn terminal(){let m=countdown(0);let(t,o,e)=observed(&m);assert_eq!(t.last().unwrap().terminal,Some(PanicState::Finished));assert!(audit(&m,&t,&o,e,1000).is_ok());}
#[test]fn state_mutation(){let m=countdown(2);let(mut t,o,e)=observed(&m);t[0].frame_ids[0]=99;assert_eq!(audit(&m,&t,&o,e,1000),Err(Reject::Mismatch));}
#[test]fn transition_mutation(){let m=countdown(2);let(mut t,o,e)=observed(&m);t[5].block=3;assert_eq!(audit(&m,&t,&o,e,1000),Err(Reject::Mismatch));}
#[test]fn coordinated_mutation(){let m=countdown(2);let(mut t,_,e)=observed(&m);let mut end=t.pop().unwrap();t.truncate(5);end.sequence=5;t.push(end);assert_eq!(audit(&m,&t,b"",e,1000),Err(Reject::Mismatch));}
#[test]fn transfer_mutation(){let m=recursive();let(mut t,o,e)=observed(&m);let s=t.iter_mut().find(|s|s.return_transfer.is_some()).unwrap();s.return_transfer=None;assert_eq!(audit(&m,&t,&o,e,1000),Err(Reject::Mismatch));}
#[test]fn stutter(){let m=countdown(2);let(mut t,o,e)=observed(&m);let row=t[5].clone();t.insert(5,row);for(i,s)in t.iter_mut().enumerate(){s.sequence=i;}assert_eq!(audit(&m,&t,&o,e,1000),Err(Reject::Mismatch));}
#[test]fn unsupported(){let mut m=countdown(0);m.blocks[3].instructions.push(Inst::Assert(3,(0,0)));assert_eq!(audit(&m,&[],b"",None,1000),Err(Reject::Unsupported));}
#[test]fn budget(){let m=countdown(2);let(t,o,e)=observed(&m);assert_eq!(audit(&m,&t,&o,e,t.len()-2),Err(Reject::Budget));}
