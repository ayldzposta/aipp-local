//! Bounded straight-line text/list identity oracle. No collection or scalar payload proof.
use aiplus::{mir::{self,Mir,Block,Inst,Term,Value},semantic::Type,heap::{Handle,Heap},exceptional_machine::{TraceStep,PanicState}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)] enum Sym { Scalar, Object(usize) }
struct Frame { id:usize, block:usize, ip:usize, slots:Vec<Option<Sym>>, dest:Option<usize> }
fn audit(m:&Mir,t:&[TraceStep])->Option<()> {
 if m.slots.len()>4096 || m.blocks.len()>1024 || t.len()>128 || m.blocks.iter().any(|b| !matches!(b.term.as_ref(),Some(Term::Return|Term::ReturnValue(_))) || b.instructions.iter().any(|i| !matches!(i,Inst::Text(..)|Inst::List(..)|Inst::Copy(..)|Inst::Const(_,Value::Int(_)|Value::Bool(_))|Inst::Invoke(..)))) {return None}
 let mut stack=vec![Frame{id:0,block:0,ip:0,slots:vec![None;m.slots.len()],dest:None}];
 let mut handles:Vec<Handle>=vec![];let mut next=1;let mut rows=t.iter().enumerate();
 while !stack.is_empty(){
  let (seq,s)=rows.next()?;let f=stack.last()?;
  if s.sequence!=seq || s.terminal.is_some() || s.pending || s.block!=f.block || s.instruction!=f.ip || s.depth!=stack.len() || s.frame_ids!=stack.iter().map(|f|f.id).collect::<Vec<_>>() || !s.safepoints.is_empty() || s.resource_failure.is_some() || s.allocation_failure.is_some(){return None}
  let expected:Vec<Vec<(usize,Handle)>>=stack.iter().map(|f|f.slots.iter().enumerate().filter_map(|(i,v)|match v{Some(Sym::Object(n))=>Some((i,handles[*n])),_=>None}).collect()).collect();
  let roots:Vec<Vec<usize>>=expected.iter().map(|v|v.iter().map(|x|x.0).collect()).collect();
  if s.frame_handles!=expected || s.frame_roots!=roots || &s.managed_slots!=roots.last()? {return None}
  let f=stack.last_mut()?;let b=m.blocks.get(f.block)?;
  if let Some(i)=b.instructions.get(f.ip){
   f.ip+=1;if s.return_transfer.is_some(){return None}
   match i {
    Inst::Text(d,_)|Inst::List(d,_)=>{
     let mut edges=vec![];if let Inst::List(_,args)=i{for a in args{if let Sym::Object(n)=(*f.slots.get(*a)?)?{edges.push(handles[n]);}}}
     let a=s.allocations.first()?;if s.allocations.len()!=1||a.pressure||a.edges!=edges||handles.contains(&a.handle){return None}
     let n=handles.len();handles.push(a.handle);*f.slots.get_mut(*d)?=Some(Sym::Object(n));
    },
    _=>{if !s.allocations.is_empty(){return None}match i{
     Inst::Const(d,_)=>*f.slots.get_mut(*d)?=Some(Sym::Scalar),
     Inst::Copy(d,a)=>{let v=(*f.slots.get(*a)?)?;*f.slots.get_mut(*d)?=Some(v);},
     Inst::Invoke(d,target,args,_)=>{let mut slots=vec![None;m.slots.len()];for(p,a)in args{*slots.get_mut(*p)?=Some((*f.slots.get(*a)?)?);}stack.push(Frame{id:next,block:*target,ip:0,slots,dest:*d});next+=1;},
     _=>return None
    }}
   }
  }else{
   if !s.allocations.is_empty(){return None}let f=stack.pop()?;
   match (b.term.as_ref()?,stack.last_mut()){
    (Term::Return,_) if f.dest.is_none()=>{if s.return_transfer.is_some(){return None}},
    (Term::ReturnValue(a),Some(parent))=>{let d=f.dest?;let v=(*f.slots.get(*a)?)?;let h=match v{Sym::Object(n)=>handles[n],_=>return None};let prior=match *parent.slots.get(d)?{Some(Sym::Object(n))=>Some(Value::Managed(handles[n])),None=>None,_=>return None};if s.return_transfer!=Some((f.id,parent.id,d,prior,Value::Managed(h))){return None}parent.slots[d]=Some(v);},
    _=>return None
   }
  }
 }
 let(seq,end)=rows.next()?;if rows.next().is_some()||end.sequence!=seq||end.terminal!=Some(PanicState::Finished)||end.depth!=0||!end.frame_handles.is_empty()||!end.frame_roots.is_empty()||!end.frame_ids.is_empty()||!end.managed_slots.is_empty()||!end.allocations.is_empty()||end.return_transfer.is_some(){return None}Some(())
}
fn fixture()->Mir{Mir{slots:vec![Type::String;4],blocks:vec![Block{instructions:vec![Inst::Text(0,"same".into()),Inst::Text(1,"same".into()),Inst::Copy(2,0),Inst::Copy(1,2),Inst::Copy(3,1)],term:Some(Term::Return)}]}}
fn run(m:&Mir)->Vec<TraceStep>{let mut t=vec![];mir::run_exceptional_trace(m,&mut Vec::new(),&mut t).unwrap();assert_eq!(audit(m,&t),Some(()));t}
#[test]fn fresh_equal_payload(){let t=run(&fixture());assert_ne!(t[0].allocations[0].handle,t[1].allocations[0].handle);}
#[test]fn alias_copy(){let t=run(&fixture());assert_eq!(t[3].frame_handles[0][0].1,t[3].frame_handles[0][2].1);}
#[test]fn overwrite(){let t=run(&fixture());assert_eq!(t[4].frame_handles[0][0].1,t[4].frame_handles[0][1].1);}
#[test]fn multiplicity(){let t=run(&fixture());assert_eq!(t[5].frame_handles[0].len(),4);}
#[test]fn root_slots(){let t=run(&fixture());assert_eq!(t[5].frame_roots[0],vec![0,1,2,3]);}
#[test]fn collision(){let m=fixture();let mut t=run(&m);t[1].allocations[0].handle=t[0].allocations[0].handle;assert_eq!(audit(&m,&t),None);}
#[test]fn alias_mutation(){let m=fixture();let mut t=run(&m);let h=t[1].allocations[0].handle;t[3].frame_handles[0][2].1=h;assert_eq!(audit(&m,&t),None);}
#[test]fn coordinated_mutation(){let m=fixture();let mut t=run(&m);t[5].frame_handles[0].pop();t[5].frame_roots[0].pop();t[5].managed_slots.pop();assert_eq!(audit(&m,&t),None);}
#[test]fn unsupported(){let mut m=fixture();m.blocks[0].instructions.push(Inst::Print(0));assert_eq!(audit(&m,&[]),None);}
#[test]fn edge_multiplicity(){let m=Mir{slots:vec![Type::String,Type::List(Box::new(Type::String))],blocks:vec![Block{instructions:vec![Inst::Text(0,"x".into()),Inst::List(1,vec![0,0])],term:Some(Term::Return)}]};let mut t=run(&m);assert_eq!(t[1].allocations[0].edges.len(),2);t[1].allocations[0].edges.pop();assert_eq!(audit(&m,&t),None);}
#[test]fn stale_heap_handle(){let mut h=Heap::new(4);let a=h.alloc(vec![]).unwrap();h.collect(&[]).unwrap();assert!(!h.contains(a));assert!(h.alloc(vec![a]).is_err());}
#[test]fn no_handle_reuse(){let mut h=Heap::new(4);let a=h.alloc(vec![]).unwrap();h.collect(&[]).unwrap();let b=h.alloc(vec![]).unwrap();assert_ne!(a,b);}
fn call()->Mir{Mir{slots:vec![Type::String;3],blocks:vec![Block{instructions:vec![Inst::Text(0,"x".into()),Inst::Invoke(Some(2),1,vec![(1,0)],(0,0)),Inst::Copy(1,0),Inst::Copy(0,2)],term:Some(Term::Return)},Block{instructions:vec![],term:Some(Term::ReturnValue(1))}]}}
#[test]fn argument_identity(){let m=call();let t=run(&m);assert_eq!(t[2].frame_handles[1][0].1,t[0].allocations[0].handle);}
#[test]fn return_identity(){let m=call();let mut t=run(&m);assert_eq!(t[2].return_transfer.unwrap().4,Value::Managed(t[0].allocations[0].handle));t[2].return_transfer=None;assert_eq!(audit(&m,&t),None);}
