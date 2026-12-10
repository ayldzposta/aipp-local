use aiplus::{mir::{self,Inst,Term,Block},semantic::Type,exceptional::{self,Kind}};
#[test] fn duplicate_registration_identity(){
 let mut m=mir::lower(b"fn main(){defer{print(1)};defer{print(2)};print(3)}").unwrap();
 let mut first=None;
 for b in &mut m.blocks {for i in &mut b.instructions {if let Inst::PushCleanup(t)=i {if let Some(x)=first{*t=x}else{first=Some(*t)}}}}
 assert_eq!(mir::verify(&m).unwrap_err().code,"MIR002");
}
#[test] fn exact_panic_target(){
 let m=mir::lower(b"fn main(){defer{print(1)};panic(\"x\")}").unwrap();
 let target=m.blocks.iter().flat_map(|b|&b.instructions).find_map(|i|if let Inst::PushCleanup(t)=i{Some(*t)}else{None}).unwrap();
 let r=exceptional::analyze(&m).unwrap();
 for (b,block) in m.blocks.iter().enumerate(){for (j,i) in block.instructions.iter().enumerate(){if matches!(i,Inst::Panic(_)){assert!(r.edges.iter().any(|e|e.block==b&&e.instruction==j&&e.kind==Kind::Panic&&e.target==Some(target)));}}}
 assert!(!r.complete);
}
#[test] fn shared_budget_rejection(){
 let m=mir::lower(b"fn main(){print(1)}").unwrap();
 assert_eq!(exceptional::analyze_with_limit(&m,0).unwrap_err().code,"SRA001");
 assert!(exceptional::analyze(&m).is_ok());
}
#[test] fn valid_large_cfg(){
 let n=128;let m=mir::Mir{slots:vec![Type::Int;64],blocks:(0..n).map(|i|Block{instructions:vec![],term:Some(if i+1<n{Term::Jump(i+1)}else{Term::Return})}).collect()};
 mir::verify(&m).unwrap();exceptional::analyze(&m).unwrap();let mut out=vec![];mir::run(&m,&mut out).unwrap();assert!(out.is_empty());
}
