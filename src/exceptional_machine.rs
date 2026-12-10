//! Bounded pushdown exploration of verified MIR control states. Not a universal proof.
use crate::{Diagnostic, mir::{self, Mir, Inst, Term, InstructionSite, CleanupReason}};
use std::collections::{HashSet, VecDeque};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PanicState { Normal, Unwinding, Aborted, Finished, Unhandled }
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Continuation { cleanup: usize, resume: Option<(usize,usize)>, base: usize, reason: CleanupReason, payload: Option<usize> }
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Frame { block: usize, ip: usize, active: Vec<usize>, continuations: Vec<Continuation> }
impl Frame { fn new(block:usize)->Self { Self{block,ip:0,active:vec![],continuations:vec![]} } }
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct State { frames: Vec<Frame>, panic: PanicState }
#[derive(Debug, Default)]
pub struct Exploration { pub states:usize, pub transitions:usize, pub returned:bool, pub unhandled:bool, pub aborted:bool, pub depth_cutoff:bool, pub complete:bool }
fn invalid()->Diagnostic { Diagnostic{code:"MIR002",start:0,end:0,message:"invalid exceptional machine transition"} }
fn exhausted()->Diagnostic { Diagnostic{code:"SRA001",start:0,end:0,message:"exceptional machine exploration budget exceeded"} }
fn unwind(s:&mut State) {
    while let Some(f)=s.frames.last_mut() {
        f.continuations.clear();
        if let Some(t)=f.active.pop() {
            f.continuations.push(Continuation{cleanup:t,resume:None,base:f.active.len(),reason:CleanupReason::Unwind,payload:None});
            f.block=t; f.ip=0; return;
        }
        s.frames.pop();
    }
    s.panic=PanicState::Unhandled;
}
fn panic(s:&mut State) {
    if s.panic==PanicState::Unwinding { s.panic=PanicState::Aborted; s.frames.clear(); }
    else { s.panic=PanicState::Unwinding; unwind(s); }
}
/// Shared runtime/analysis check: a resume must identify the exact dispatch and reason.
pub(crate) fn matches_resume(m:&Mir, cleanup:usize, site:InstructionSite, reason:CleanupReason)->bool {
    let Some(ip)=site.instruction.checked_sub(1) else{return false};
    match m.blocks.get(site.block).and_then(|b|b.instructions.get(ip)) {
        Some(Inst::RunCleanup(t))=>*t==cleanup && reason==CleanupReason::Normal,
        Some(Inst::RunCleanupExit(t,r))=>*t==cleanup && *r==reason,
        _=>false,
    }
}
/// Explore both branch outcomes and potential language panics. Depth truncation is explicit;
/// resource failures and concrete value feasibility are outside this abstraction.
pub fn explore(m:&Mir, max_depth:usize, limit:usize)->Result<Exploration,Diagnostic> {
    let mut budget=limit.min(20_000_000);
    mir::verify_with_budget(m,&mut budget)?;
    let owners=mir::cleanup_owners(m,&mut budget)?;
    let mut out=Exploration::default();
    let mut seen=HashSet::new();
    let mut queue=VecDeque::from([State{frames:vec![Frame::new(0)],panic:PanicState::Normal}]);
    while let Some(mut s)=queue.pop_front() {
        let cost=s.frames.iter().fold(1usize,|n,f|n.saturating_add(1+f.active.len()+f.continuations.len()));
        budget=budget.checked_sub(cost).ok_or_else(exhausted)?;
        if !seen.insert(s.clone()){continue} out.states+=1;
        match s.panic { PanicState::Finished=>{out.returned=true;continue},PanicState::Unhandled=>{out.unhandled=true;continue},PanicState::Aborted=>{out.aborted=true;continue},_=>{} }
        let depth=s.frames.len();
        let f=s.frames.last_mut().ok_or_else(invalid)?;
        if owners[f.block]!=f.continuations.last().map(|c|c.cleanup){return Err(invalid())}
        let b=&m.blocks[f.block];
        if f.continuations.iter().any(|c|c.payload.is_some_and(|v|v>=m.slots.len())){return Err(invalid())}
        let mut extra=None;
        if let Some(i)=b.instructions.get(f.ip) {
            f.ip+=1;
            match i {
                Inst::PushCleanup(t)=>{if f.active.contains(t){return Err(invalid())} f.active.push(*t);},
                Inst::RunCleanup(t)|Inst::RunCleanupExit(t,_)=>{
                    if f.active.pop()!=Some(*t){return Err(invalid())}
                    let reason=match i{Inst::RunCleanupExit(_,r)=>*r,_=>CleanupReason::Normal};
                    if !matches_resume(m,*t,InstructionSite{block:f.block,instruction:f.ip},reason){return Err(invalid())}
                    f.continuations.push(Continuation{cleanup:*t,resume:Some((f.block,f.ip)),base:f.active.len(),reason,payload:match reason{CleanupReason::Return(Some(v))|CleanupReason::ResultPropagation(v)=>Some(v),_=>None}}); f.block=*t; f.ip=0;
                },
                Inst::Invoke(_,t,_,_)=>{if depth>=max_depth.min(64){out.depth_cutoff=true;continue} s.frames.push(Frame::new(*t));},
                Inst::Panic(_)=>panic(&mut s),
                Inst::Assert(..)|Inst::Binary(..)|Inst::BinaryAt(..)|Inst::Index(..)|Inst::Builtin(..)=>{let mut p=s.clone();panic(&mut p);extra=Some(p);},
                Inst::PopCleanup=>return Err(invalid()),
                _=>{},
            }
        } else {
            match b.term.as_ref().ok_or_else(invalid)? {
                Term::Jump(t)=>{f.block=*t;f.ip=0;},
                Term::Branch(_,a,c)=>{f.block=*a;f.ip=0;let mut other=s.clone();let g=other.frames.last_mut().ok_or_else(invalid)?;g.block=*c;extra=Some(other);},
                Term::CleanupEnd=>{
                    let c=f.continuations.pop().ok_or_else(invalid)?;
                    if f.active.len()!=c.base{return Err(invalid())}
                    if let Some((block,ip))=c.resume{if !matches_resume(m,c.cleanup,InstructionSite{block,instruction:ip},c.reason){return Err(invalid())}f.block=block;f.ip=ip;}else{if c.reason!=CleanupReason::Unwind||s.panic!=PanicState::Unwinding{return Err(invalid())}unwind(&mut s);}
                },
                Term::Return|Term::ReturnValue(_)=>{if !f.active.is_empty()||!f.continuations.is_empty(){return Err(invalid())}s.frames.pop();if s.frames.is_empty(){s.panic=if s.panic==PanicState::Unwinding{PanicState::Unhandled}else{PanicState::Finished};}},
            }
        }
        queue.push_back(s);out.transitions+=1;
        if let Some(other)=extra{queue.push_back(other);out.transitions+=1;}
    }
    // Deliberately not a certificate: abstract panic coverage and value/root correspondence are incomplete.
    Ok(out)
}

/// Finite control summaries for the unbounded-call abstraction. No claim about
/// concrete branch feasibility, resource limits, or full heap reachability.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outcomes { pub returned: bool, pub unhandled: bool, pub aborted: bool }
impl Outcomes {
    fn union(&mut self, other: Self) -> bool {
        let old = *self;
        self.returned |= other.returned;
        self.unhandled |= other.unhandled;
        self.aborted |= other.aborted;
        *self != old
    }
}
#[derive(Debug)]
pub struct Saturation {
    pub main: Outcomes,
    pub summaries: std::collections::BTreeMap<(usize,bool), Outcomes>,
    pub rounds: usize,
    pub states: usize,
    pub payload_checks: usize,
    pub complete: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Local { frame: Frame, pending: bool }

/// Explicit inventory: only RUN002/RUN006 start language unwind. Other errors
/// terminate execution outside this abstraction (including resource exhaustion).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanicEffect { Never, May, Always, Call }
pub fn panic_effect(i: &Inst) -> PanicEffect {
    match i {
        Inst::Panic(_) => PanicEffect::Always,
        Inst::Assert(..)|Inst::Binary(..)|Inst::BinaryAt(..)|Inst::Index(..)|Inst::Builtin(..) => PanicEffect::May,
        Inst::Invoke(..) => PanicEffect::Call,
        Inst::StringOp(..)|Inst::Text(..)|Inst::FileOpen(..)|Inst::FileRead(..)|Inst::FileClose(..)|Inst::FileClosed(..)|Inst::PushCleanup(..)|Inst::RunCleanup(..)|Inst::RunCleanupExit(..)|Inst::PopCleanup|Inst::Const(..)|Inst::Copy(..)|Inst::Print(..)|Inst::List(..)|Inst::Wrap(..)|Inst::IsSome(..)|Inst::Unwrap(..)|Inst::IsOk(..)|Inst::ResultValue(..)|Inst::Record(..)|Inst::Field(..)|Inst::Enum(..)|Inst::Layout(..) => PanicEffect::Never,
    }
}
fn charge(budget: &mut usize, n: usize) -> Result<(),Diagnostic> {
    *budget = budget.checked_sub(n).ok_or_else(exhausted)?; Ok(())
}
fn local_unwind(mut s: Local, q: &mut VecDeque<Local>, out: &mut Outcomes) {
    s.pending = true;
    s.frame.continuations.clear();
    if let Some(t) = s.frame.active.pop() {
        s.frame.continuations.push(Continuation { cleanup:t, resume:None, base:s.frame.active.len(), reason:CleanupReason::Unwind, payload:None });
        s.frame.block=t; s.frame.ip=0; q.push_back(s);
    } else { out.unhandled=true; }
}
fn local_panic(s: Local, q: &mut VecDeque<Local>, out: &mut Outcomes) {
    if s.pending { out.aborted=true; } else { local_unwind(s,q,out); }
}
/// Managed payload obligations are checked against the actual runtime pruning
/// map before dispatch. During cleanup and pending panic pruning is disabled;
/// suspended callers are scanned conservatively. This is a slot-level audit,
/// not a proof of heap reachability or of all temporary allocation roots.
fn payload_check(m:&Mir, maps:Option<&Vec<Vec<Vec<usize>>>>, f:&Frame, pending:bool, reason:CleanupReason) -> Result<Option<usize>,Diagnostic> {
    let payload=match reason { CleanupReason::Return(Some(v))|CleanupReason::ResultPropagation(v)=>Some(v), _=>None };
    if let Some(v)=payload {
        let ty=m.slots.get(v).ok_or_else(invalid)?;
        if !matches!(ty,crate::semantic::Type::Int|crate::semantic::Type::Bool|crate::semantic::Type::Decimal|crate::semantic::Type::Unit) && !pending && f.continuations.is_empty() {
            if let Some(maps)=maps { if maps[f.block][f.ip].binary_search(&v).is_err(){return Err(invalid())} }
        }
    }
    Ok(payload)
}
fn summarize(m:&Mir, entry:usize, pending:bool, owners:&[Option<usize>], maps:Option<&Vec<Vec<Vec<usize>>>>, summaries:&std::collections::BTreeMap<(usize,bool),Outcomes>, budget:&mut usize, states:&mut usize, checks:&mut usize, dependencies:&mut HashSet<(usize,bool)>)->Result<Outcomes,Diagnostic>{
    let mut out=Outcomes::default();
    let mut q=VecDeque::from([Local{frame:Frame::new(entry),pending}]);
    let mut seen=HashSet::new();
    while let Some(mut s)=q.pop_front(){
        charge(budget,1+s.frame.active.len()+s.frame.continuations.len())?;
        if !seen.insert(s.clone()){continue} *states+=1;
        let f=&mut s.frame;
        if owners[f.block]!=f.continuations.last().map(|c|c.cleanup){return Err(invalid())}
        let b=&m.blocks[f.block];
        if let Some(i)=b.instructions.get(f.ip){
            match panic_effect(i){
                PanicEffect::Always=>{local_panic(s,&mut q,&mut out);continue},
                PanicEffect::May=>local_panic(s.clone(),&mut q,&mut out),
                _=>{},
            }
            let f=&mut s.frame;
            match i {
                Inst::PushCleanup(t)=>{if f.active.contains(t){return Err(invalid())} f.active.push(*t); f.ip+=1;},
                Inst::RunCleanup(t)|Inst::RunCleanupExit(t,_)=>{
                    let reason=match i{Inst::RunCleanupExit(_,r)=>*r,_=>CleanupReason::Normal};
                    let payload=payload_check(m,maps,f,s.pending,reason)?;
                    if payload.is_some(){*checks+=1;}
                    if f.active.pop()!=Some(*t){return Err(invalid())}
                    f.ip+=1;
                    if !matches_resume(m,*t,InstructionSite{block:f.block,instruction:f.ip},reason){return Err(invalid())}
                    f.continuations.push(Continuation{cleanup:*t,resume:Some((f.block,f.ip)),base:f.active.len(),reason,payload});
                    f.block=*t;f.ip=0;
                },
                Inst::Invoke(_,t,_,_)=>{
                    dependencies.insert((*t,s.pending));
                    let result=summaries.get(&(*t,s.pending)).ok_or_else(invalid)?;
                    if result.aborted{out.aborted=true;}
                    if result.unhandled{local_unwind(s.clone(),&mut q,&mut out);}
                    if !result.returned{continue}
                    s.frame.ip+=1;
                },
                Inst::PopCleanup=>return Err(invalid()),
                _=>f.ip+=1,
            }
        }else{
            match b.term.as_ref().ok_or_else(invalid)?{
                Term::Jump(t)=>{f.block=*t;f.ip=0;},
                Term::Branch(_,a,c)=>{f.block=*a;f.ip=0;let mut other=s.clone();other.frame.block=*c;q.push_back(other);},
                Term::CleanupEnd=>{
                    let c=f.continuations.pop().ok_or_else(invalid)?;
                    if f.active.len()!=c.base{return Err(invalid())}
                    if let Some((block,ip))=c.resume{
                        if !matches_resume(m,c.cleanup,InstructionSite{block,instruction:ip},c.reason){return Err(invalid())}
                        f.block=block;f.ip=ip;
                    }else{
                        if !s.pending||c.reason!=CleanupReason::Unwind{return Err(invalid())}
                        local_unwind(s,&mut q,&mut out);continue
                    }
                },
                Term::Return|Term::ReturnValue(_)=>{
                    if !f.active.is_empty()||!f.continuations.is_empty(){return Err(invalid())}
                    out.returned=true;continue
                },
            }
        }
        q.push_back(s);
    }
    Ok(out)
}
/// Least fixed point over entry and incoming panic context. Calls compose
/// summaries at their own continuation, never enumerate recursive frame depth.
/// Each summary has three monotone bits; at most 3*N strict increases occur.
/// Local cleanup state exploration remains budgeted and fails closed.
pub fn saturate_reference(m:&Mir, limit:usize)->Result<Saturation,Diagnostic>{
    let mut budget=limit.min(20_000_000);
    mir::verify_with_budget(m,&mut budget)?;
    let owners=mir::cleanup_owners(m,&mut budget)?;
    let maps=mir::root_maps(m);
    let mut summaries=std::collections::BTreeMap::new();
    summaries.insert((0,false),Outcomes::default());
    for b in &m.blocks { for i in &b.instructions { if let Inst::Invoke(_,t,_,_)=i { for pending in [false,true] { summaries.insert((*t,pending),Outcomes::default()); } } } }
    let mut rounds=0;let mut states=0;let mut payload_checks=0;
    loop {
        rounds+=1;
        let old=summaries.clone();
        let mut changed=false;
        for (&key,value) in summaries.iter_mut(){
            charge(&mut budget,1)?;
            let next=summarize(m,key.0,key.1,&owners,maps.as_ref(),&old,&mut budget,&mut states,&mut payload_checks,&mut HashSet::new())?;
            changed|=value.union(next);
        }
        if !changed {break;}
    }
    Ok(Saturation{main:summaries[&(0,false)],summaries,rounds,states,payload_checks,complete:false})
}

pub fn saturate(m:&Mir, limit:usize)->Result<Saturation,Diagnostic>{
    let mut budget=limit.min(20_000_000);
    mir::verify_with_budget(m,&mut budget)?;
    let owners=mir::cleanup_owners(m,&mut budget)?;
    let maps=mir::root_maps(m);
    let mut summaries=std::collections::BTreeMap::new();
    summaries.insert((0,false),Outcomes::default());
    for b in &m.blocks { for i in &b.instructions { if let Inst::Invoke(_,t,_,_)=i { for pending in [false,true] { summaries.insert((*t,pending),Outcomes::default()); } } } }
    let mut rounds=0;let mut states=0;let mut payload_checks=0;
    let mut queue:VecDeque<_>=summaries.keys().copied().collect();
    let mut queued:HashSet<_>=queue.iter().copied().collect();
    let mut reverse:std::collections::BTreeMap<(usize,bool),std::collections::BTreeSet<(usize,bool)>>=std::collections::BTreeMap::new();
    while let Some(key)=queue.pop_front(){
        queued.remove(&key); rounds+=1; charge(&mut budget,1)?;
        let mut dependencies=HashSet::new();
        let next=summarize(m,key.0,key.1,&owners,maps.as_ref(),&summaries,&mut budget,&mut states,&mut payload_checks,&mut dependencies)?;
        for dep in dependencies {charge(&mut budget,1)?;reverse.entry(dep).or_default().insert(key);}
        if summaries.get_mut(&key).ok_or_else(invalid)?.union(next){
            if let Some(users)=reverse.get(&key){for &user in users{charge(&mut budget,1)?;if queued.insert(user){queue.push_back(user);}}}
        }
    }
    Ok(Saturation{main:summaries[&(0,false)],summaries,rounds,states,payload_checks,complete:false})
}

/// Runtime observation before an instruction or terminator. Diagnostic traces
/// are opt-in; no heap handles or concrete values are exposed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceStep {
    pub block:usize, pub instruction:usize, pub depth:usize, pub pending:bool,
    pub sequence:usize, pub terminal:Option<PanicState>, pub frame_roots:Vec<Vec<usize>>,
    pub return_transfer:Option<(usize,usize,usize,Option<crate::mir::Value>,crate::mir::Value)>, pub payload_values:Vec<(usize,usize,usize,crate::mir::Value)>, pub frame_ids:Vec<usize>, pub cleanup_ids:Vec<Vec<usize>>, pub resume_ids:Vec<Vec<usize>>, pub frame_handles:Vec<Vec<(usize,crate::heap::Handle)>>, pub safepoints:Vec<crate::safepoint_audit::Safepoint>,
    pub allocations:Vec<crate::heap_provenance::Allocation>,
    pub ownership_events:Vec<crate::resource_accounting::OwnershipEvent>,
    pub allocation_attempts:Vec<crate::resource_accounting::Attempt>,
    pub allocation_failure:Option<crate::resource_accounting::AllocationFailure>,
    pub rollback:Option<crate::resource_accounting::Rollback>,
    pub resource_failure:Option<&'static str>,
    pub resource_events:Vec<crate::resource_accounting::Observation>,
    pub lifecycle_events:Vec<crate::cleanup_audit::RuntimeLifecycleEvent>,
    pub active:Vec<usize>, pub continuations:Vec<(usize,CleanupReason)>, pub managed_slots:Vec<usize>,
}
/// Replay the control projection without executing I/O or trusting observed stack state.
/// Branch feasibility and heap identity are intentionally outside this audit.
pub fn audit_trace(m:&Mir, trace:&[TraceStep], limit:usize)->Result<(),Diagnostic>{
    audit_trace_budget(m,trace,&mut limit.min(20_000_000))
}
pub(crate) fn audit_trace_budget(m:&Mir,trace:&[TraceStep],budget:&mut usize)->Result<(),Diagnostic>{
    audit_projection(m,trace,budget,false)
}
pub(crate) fn audit_failure_prefix(m:&Mir,trace:&[TraceStep],budget:&mut usize)->Result<(),Diagnostic>{audit_projection(m,trace,budget,true)}
fn audit_projection(m:&Mir,trace:&[TraceStep],budget:&mut usize,failure:bool)->Result<(),Diagnostic>{
    mir::verify_with_budget(m,budget)?;
    let owners=mir::cleanup_owners(m,budget)?;
    if trace.len()<2&&!failure||trace.is_empty(){return Err(invalid())}
    let maps=mir::root_maps(m);
    let mut candidates=vec![State{frames:vec![Frame::new(0)],panic:PanicState::Normal}];
    for (index,step) in trace.iter().enumerate(){
        charge(budget,1)?;
        if step.sequence!=index{return Err(invalid())}
        if failure && (step.terminal.is_some() || (step.resource_failure.is_some() != (index+1==trace.len()))){return Err(invalid())}
        if let Some(terminal)=step.terminal {
            if step.depth!=0||step.pending||step.block!=0||step.instruction!=0||!step.active.is_empty()||!step.continuations.is_empty()||!step.managed_slots.is_empty()||!step.frame_roots.is_empty()||index+1!=trace.len()||!matches!(terminal,PanicState::Finished|PanicState::Unhandled|PanicState::Aborted)||!candidates.iter().any(|s|s.panic==terminal&&s.frames.is_empty()){return Err(invalid())}
            return Ok(())
        }
        if index+1==trace.len()&&!failure{return Err(invalid())}
        charge(budget,step.active.len().saturating_add(step.continuations.len()).saturating_add(step.managed_slots.len()).saturating_add(step.frame_roots.len()))?;
        let mut next=HashSet::new();
        for state in candidates {
            charge(budget,1+state.frames.len())?;
            let Some(f)=state.frames.last() else{continue};
            if f.block!=step.block||f.ip!=step.instruction||state.frames.len()!=step.depth|| (state.panic==PanicState::Unwinding)!=step.pending||f.active!=step.active||!f.continuations.iter().map(|c|(c.cleanup,c.reason)).eq(step.continuations.iter().copied()){continue}
            if step.frame_roots.len()!=state.frames.len()||step.frame_roots.last()!=Some(&step.managed_slots){return Err(invalid())}
            for (level,(frame,roots)) in state.frames.iter().zip(&step.frame_roots).enumerate(){
                charge(budget,1+roots.len()+frame.continuations.len())?;
                if roots.windows(2).any(|w|w[0]>=w[1])||roots.iter().any(|&v|!managed_slot(m,v)){return Err(invalid())}
                // At a call boundary, preserve previously observed live managed slots.
                if level+1<state.frames.len() && index>0 {
                    let prev=&trace[index-1];
                    if prev.depth==level+1 && step.depth==prev.depth+1 {
                        if let Some(Inst::Invoke(dest,_,_,_))=m.blocks[prev.block].instructions.get(prev.instruction){
                            for &v in &prev.managed_slots {
                                charge(budget,1)?;
                                let needed=maps.as_ref().map_or(true,|map|map[frame.block][frame.ip].binary_search(&v).is_ok());
                                if Some(v)!=*dest && needed && !roots.contains(&v){return Err(invalid())}
                            }
                        }
                    } else if let Some(old)=prev.frame_roots.get(level) {
                        if prev.depth>level+1 && old!=roots{return Err(invalid())}
                    }
                }
                for c in &frame.continuations {if let Some(v)=c.payload{if managed_slot(m,v)&&!roots.contains(&v){return Err(invalid())}}}
            }
            let block=&m.blocks[f.block];
            let required=if let Some(i)=block.instructions.get(f.ip){mir::operands(i).0}else{match block.term.as_ref(){Some(Term::ReturnValue(v))=>vec![*v],_=>vec![]}};
            if required.iter().any(|&v|managed_slot(m,v)&&!step.managed_slots.contains(&v)){return Err(invalid())}
            if failure&&index+1==trace.len(){
                if step.resource_failure==Some("RUN004")&& !step.allocation_attempts.is_empty()&&step.allocation_attempts.len()<=crate::heap_provenance::expected(block.instructions.get(f.ip))&&step.allocation_attempts.last().is_some_and(|a|a.handle.is_none()){return Ok(())}
                continue
            }
            for successor in replay_successors(m,&owners,state,budget)?{next.insert(successor);}
        }
        if next.is_empty(){return Err(invalid())}
        candidates=next.into_iter().collect();
    }
    Err(invalid())
}
fn managed_slot(m:&Mir,v:usize)->bool{
    m.slots.get(v).is_some_and(|ty|!matches!(ty,crate::semantic::Type::Int|crate::semantic::Type::Bool|crate::semantic::Type::Decimal|crate::semantic::Type::Unit))
}

fn replay_successors(m:&Mir, owners:&[Option<usize>], mut s:State,budget:&mut usize)->Result<Vec<State>,Diagnostic>{
        charge(budget,1+s.frames.len())?;
        let f=s.frames.last_mut().ok_or_else(invalid)?;
        if owners[f.block]!=f.continuations.last().map(|c|c.cleanup){return Err(invalid())}
        let b=&m.blocks[f.block];
        if f.continuations.iter().any(|c|c.payload.is_some_and(|v|v>=m.slots.len())){return Err(invalid())}
        let mut extra=None;
        if let Some(i)=b.instructions.get(f.ip) {
            f.ip+=1;
            match i {
                Inst::PushCleanup(t)=>{if f.active.contains(t){return Err(invalid())} f.active.push(*t);},
                Inst::RunCleanup(t)|Inst::RunCleanupExit(t,_)=>{
                    if f.active.pop()!=Some(*t){return Err(invalid())}
                    let reason=match i{Inst::RunCleanupExit(_,r)=>*r,_=>CleanupReason::Normal};
                    if !matches_resume(m,*t,InstructionSite{block:f.block,instruction:f.ip},reason){return Err(invalid())}
                    f.continuations.push(Continuation{cleanup:*t,resume:Some((f.block,f.ip)),base:f.active.len(),reason,payload:match reason{CleanupReason::Return(Some(v))|CleanupReason::ResultPropagation(v)=>Some(v),_=>None}}); f.block=*t; f.ip=0;
                },
                Inst::Invoke(_,t,_,_)=>{charge(budget,1)?; s.frames.push(Frame::new(*t));},
                Inst::Panic(_)=>panic(&mut s),
                Inst::Assert(..)|Inst::Binary(..)|Inst::BinaryAt(..)|Inst::Index(..)|Inst::Builtin(..)=>{let mut p=s.clone();panic(&mut p);extra=Some(p);},
                Inst::PopCleanup=>return Err(invalid()),
                _=>{},
            }
        } else {
            match b.term.as_ref().ok_or_else(invalid)? {
                Term::Jump(t)=>{f.block=*t;f.ip=0;},
                Term::Branch(_,a,c)=>{f.block=*a;f.ip=0;let mut other=s.clone();let g=other.frames.last_mut().ok_or_else(invalid)?;g.block=*c;extra=Some(other);},
                Term::CleanupEnd=>{
                    let c=f.continuations.pop().ok_or_else(invalid)?;
                    if f.active.len()!=c.base{return Err(invalid())}
                    if let Some((block,ip))=c.resume{if !matches_resume(m,c.cleanup,InstructionSite{block,instruction:ip},c.reason){return Err(invalid())}f.block=block;f.ip=ip;}else{if c.reason!=CleanupReason::Unwind||s.panic!=PanicState::Unwinding{return Err(invalid())}unwind(&mut s);}
                },
                Term::Return|Term::ReturnValue(_)=>{if !f.active.is_empty()||!f.continuations.is_empty(){return Err(invalid())}s.frames.pop();if s.frames.is_empty(){s.panic=if s.panic==PanicState::Unwinding{PanicState::Unhandled}else{PanicState::Finished};}},
            }
        }
    let mut next=vec![s]; if let Some(other)=extra{next.push(other);} Ok(next)
}
