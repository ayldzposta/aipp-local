use aiplus::{runtime,mir};
#[test]
fn production_paths() {
 let mut rows=String::new();
 for n in (0i64..4198).chain([9999,10000,i64::MAX-1,i64::MAX]) {
  let src=format!("fn main(){{let x:Int={};print(to_string(x))}}",n);
  let mut i=Vec::new(); let mut m=Vec::new();
  runtime::run(src.as_bytes(),&mut i).unwrap();
  let ir=mir::lower(src.as_bytes()).unwrap();
  assert!(ir.blocks.iter().flat_map(|b| &b.instructions).any(|x| matches!(x,mir::Inst::Builtin(_,op,_,_) if op=="to_string")));
  mir::PreparedMir::new(&ir).unwrap().run_general(&mut m).unwrap();
  assert_eq!(i,format!("{}\n",n).as_bytes()); assert_eq!(i,m);
  rows.push_str(&format!("{}\t{}\t{}\n",n,String::from_utf8(i).unwrap().trim_end_matches('\n'),String::from_utf8(m).unwrap().trim_end_matches('\n')));
 }
 if let Some(p)=std::env::var_os("PRP_WITNESS_PATH"){std::fs::write(p,rows).unwrap();}
}
