//! PLR bounded scalar replay, extended from historical PCR with independent integer countdown evaluation.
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
    if !m.slots.iter().all(|x|matches!(x,Type::Int|Type::Bool|Type::Unit)) || !m.blocks.iter().all(|b| {
        b.instructions.iter().all(|i|matches!(i,Inst::Const(_,Value::Int(_)|Value::Bool(_))|Inst::Copy(..)|Inst::Print(..)|Inst::Invoke(..)|Inst::Panic(..)) || matches!(i,Inst::Binary(_,op,_,_)|Inst::BinaryAt(_,op,_,_,_) if op=="-" || op==">")) && matches!(b.term.as_ref(),Some(Term::Jump(..)|Term::Branch(..)|Term::Return|Term::ReturnValue(..)))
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
                Inst::Binary(d,op,a,b)|Inst::BinaryAt(d,op,a,b,_)=>{let (Value::Int(x),Value::Int(y))=(read(f,*a)?,read(f,*b)?) else{return Err(Reject::Unsupported)};let v=match op.as_str(){"-"=>Value::Int(x.checked_sub(y).ok_or(Reject::Invalid)?),">"=>Value::Bool(x>y),_=>return Err(Reject::Unsupported)};write(f,*d,v)?;},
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
fn observed(m:&Mir)->(Vec<TraceStep>,Vec<u8>,Option<&'static str>){let mut t=vec![];let mut o=vec![];let e=mir::run_exceptional_trace(m,&mut o,&mut t).err().map(|e|e.code);(t,o,e)}
fn countdown(n:i64)->Mir{Mir{slots:vec![Type::Int,Type::Int,Type::Int,Type::Bool],blocks:vec![
 Block{instructions:vec![Inst::Const(0,Value::Int(n)),Inst::Const(1,Value::Int(1)),Inst::Const(2,Value::Int(0))],term:Some(Term::Jump(1))},
 Block{instructions:vec![Inst::Binary(3,">".into(),0,2)],term:Some(Term::Branch(3,2,3))},
 Block{instructions:vec![Inst::Print(0),Inst::Binary(0,"-".into(),0,1)],term:Some(Term::Jump(1))},
 Block{instructions:vec![],term:Some(Term::Return)}]}}
#[test]fn countdown_progress(){for n in 0..32{let m=countdown(n);let(t,o,e)=observed(&m);assert_eq!(e,None);assert_eq!(audit(&m,&t,&o,e,1000),Ok(7+5*n as usize));assert_eq!(o,(1..=n).rev().map(|i|format!("{i}\n")).collect::<String>().as_bytes());}}
#[test]fn bounded_recursion(){let m=mir::lower(b"fn f(n:Int)->Int{if n>0{return f(n-1)};return n}\nfn main(){print(f(8))}").unwrap();let(t,o,e)=observed(&m);assert_eq!(e,None);assert_eq!(o,b"0\n");assert!(audit(&m,&t,&o,e,1000).is_ok());assert_eq!(t.iter().map(|s|s.depth).max(),Some(10));}
#[test]fn budget_rejection(){let m=countdown(8);let(t,o,e)=observed(&m);let n=audit(&m,&t,&o,e,1000).unwrap();assert_eq!(audit(&m,&t,&o,e,n-1),Err(Reject::Budget));assert_eq!(audit(&m,&t,&o,e,n),Ok(n));}
#[test]fn stutter_rejection(){let m=countdown(4);let(mut t,o,e)=observed(&m);let duplicate=t[5].clone();t.insert(5,duplicate);for(i,s)in t.iter_mut().enumerate(){s.sequence=i;}assert_eq!(audit(&m,&t,&o,e,1000),Err(Reject::Mismatch));}
#[test]fn premature_terminal(){let m=countdown(4);let(mut t,o,e)=observed(&m);let mut end=t.pop().unwrap();t.truncate(5);end.sequence=5;t.push(end);assert_eq!(audit(&m,&t,b"",e,1000),Err(Reject::Mismatch));assert_eq!(audit(&m,&t,&o,e,1000),Err(Reject::Mismatch));}
#[test]fn unsupported_rejection(){let mut m=countdown(4);m.blocks[3].instructions.push(Inst::Assert(3,(0,0)));assert_eq!(audit(&m,&[],b"",None,1000),Err(Reject::Unsupported));}
fn cleanup(src:&str,output:&[u8],error:Option<&str>,terminal:PanicState,dispatch:&[usize]){let m=mir::lower(src.as_bytes()).unwrap();let(t,o,e)=observed(&m);assert_eq!(e,error);assert_eq!(o,output);assert_eq!(t.last().unwrap().terminal,Some(terminal));let ids:Vec<_>=t.iter().flat_map(|s|&s.lifecycle_events).filter(|e|e.event.to==aiplus::cleanup_audit::Lifecycle::Executing).map(|e|e.registration).collect();assert_eq!(ids,dispatch);aiplus::cleanup_audit::dlc_check(&m,&t,&o,20_000_000).unwrap();}
#[test]fn cleanup_progress(){cleanup("fn main(){defer{print(1)};defer{print(2)};print(3)}",b"3\n2\n1\n",None,PanicState::Finished,&[1,0]);cleanup("fn f(){defer{print(2)};panic(\"x\")}\nfn main(){defer{print(1)};f()}",b"2\n1\n",Some("RUN006"),PanicState::Unhandled,&[1,0]);}
#[test]fn double_panic_terminal(){cleanup("fn main(){defer{print(1)};defer{panic(\"y\")};panic(\"x\")}",b"",Some("RUN006"),PanicState::Aborted,&[1]);}
#[test]fn interrupted_return_terminal(){cleanup("fn f()->Int{defer{print(1)};defer{panic(\"x\")};return 42}\nfn main(){defer{print(9)};print(f())}",b"1\n9\n",Some("RUN006"),PanicState::Unhandled,&[2,1,0]);}
#[test]fn resource_exhaustion(){let m=mir::lower(b"fn main(){while true{}}").unwrap();let(t,o,e)=observed(&m);assert_eq!(e,Some("RUN004"));assert!(o.is_empty());assert_eq!(t.len(),100001);assert!(t.iter().all(|s|s.terminal.is_none()));assert_eq!(t.last().unwrap().resource_failure,Some("RUN004"));}
