#[cfg(not(feature="control"))]
#[test]
fn runtime_gc_phases(){
 let m=aiplus::mir::lower(b"fn main(){var i=0;while i<1000{let x=[i];i=x[0]+1};print(i)}").unwrap();
 let mut out=Vec::new();let p=aiplus::mir::profile(&m,&mut out).unwrap();
 assert_eq!(out,b"1000\n");assert!(p.collections>0);
 assert!(p.gc_validation_ns+p.gc_mark_ns+p.gc_sweep_ns<=p.gc_ns);
 let mut normal=Vec::new();aiplus::mir::run(&m,&mut normal).unwrap();assert_eq!(normal,out);
}
