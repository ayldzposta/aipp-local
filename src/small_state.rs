//! Independent executable oracle for a deliberately restricted scalar MIR subset.
//! Unsupported instructions fail closed; no runtime interpreter or saturation calls.
use crate::{Diagnostic,mir::{Mir,Inst,Term,Value}};
fn invalid()->Diagnostic{Diagnostic{code:"MIR002",start:0,end:0,message:"unsupported small-state oracle transition"}}
pub fn run(m:&Mir,mut fuel:usize)->Result<Vec<i64>,Diagnostic>{
 crate::mir::verify(m)?;let mut slots:Vec<Option<Value>>=vec![None;m.slots.len()];let mut pc=0;let mut ip=0;let mut out=vec![];
 loop{fuel=fuel.checked_sub(1).ok_or(Diagnostic{code:"SRA001",start:0,end:0,message:"small-state fuel exhausted"})?;let b=&m.blocks[pc];let get=|v:usize|slots[v].ok_or_else(invalid);
 if let Some(i)=b.instructions.get(ip){match i{
 Inst::Const(d,v @ (Value::Int(_)|Value::Bool(_)))=>slots[*d]=Some(*v),
 Inst::Copy(d,a)=>{let v=get(*a)?;slots[*d]=Some(v);},
 Inst::Print(a)=>{let Value::Int(v)=get(*a)? else{return Err(invalid())};out.push(v);},
 Inst::Binary(d,op,a,b)|Inst::BinaryAt(d,op,a,b,_)=>{let (Value::Int(a),Value::Int(b))=(get(*a)?,get(*b)?)else{return Err(invalid())};let v=match op.as_str(){"+"=>Value::Int(a.checked_add(b).ok_or_else(invalid)?),"-"=>Value::Int(a.checked_sub(b).ok_or_else(invalid)?),"<"=>Value::Bool(a<b),"=="=>Value::Bool(a==b),_=>return Err(invalid())};slots[*d]=Some(v);},
 _=>return Err(invalid())}ip+=1;
 }else{match b.term.as_ref().ok_or_else(invalid)?{Term::Return=>return Ok(out),Term::Jump(t)=>pc=*t,Term::Branch(a,t,f)=>{let Value::Bool(v)=get(*a)? else{return Err(invalid())};pc=if v{*t}else{*f};},_=>return Err(invalid())}ip=0;}}
}
