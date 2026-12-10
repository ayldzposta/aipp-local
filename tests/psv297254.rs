use aiplus::{mir,exceptional_machine::{saturate,explore,audit_trace}};
#[test] fn recursive_fixed_point(){
    let m=mir::lower(b"fn f(n:Int){if n>0{f(n-1)}}\nfn main(){f(3)}").unwrap();
    let r=saturate(&m,2_000_000).unwrap();
    assert!(r.main.returned);assert!(r.rounds>1);assert!(!r.complete);
    assert!(explore(&m,2,1_000_000).unwrap().depth_cutoff);
}
#[test] fn recursive_no_base(){
    let m=mir::lower(b"fn f(){f()}\nfn main(){f()}").unwrap();
    let r=saturate(&m,2_000_000).unwrap();assert!(!r.main.returned);assert!(!r.main.unhandled);
}
#[test] fn pending_context(){
    let m=mir::lower(b"fn f(){defer{print(2)};print(1)}\nfn main(){defer{f()};panic(\"x\")}").unwrap();
    let r=saturate(&m,2_000_000).unwrap();assert!(r.main.unhandled);assert!(!r.main.aborted);
    assert!(r.summaries.iter().any(|(&(entry,pending),v)|entry!=0&&pending&&v.returned));
}
#[test] fn generated_small_cleanup_programs(){
    // Exhaustive Cartesian product of this finite grammar, not all MIR.
    for body in ["print(1)","panic(\"x\")"] {for cleanup in ["print(2)","panic(\"y\")"] {for nested in [false,true] {
        let d=if nested{format!("defer{{print(3)}};{cleanup}")}else{cleanup.to_owned()};
        let source=format!("fn main(){{defer{{{d}}};{body}}}");
        let m=mir::lower(source.as_bytes()).unwrap();
        let r=saturate(&m,2_000_000).unwrap();let b=explore(&m,8,2_000_000).unwrap();
        assert_eq!((r.main.returned,r.main.unhandled,r.main.aborted),(b.returned,b.unhandled,b.aborted));
        let mut trace=vec![];let mut output=vec![];let result=mir::run_exceptional_trace(&m,&mut output,&mut trace);
        audit_trace(&m,&trace,2_000_000).unwrap();assert_eq!(result.is_ok(),r.main.returned);
    }}}
}
#[test] fn budget_rejection(){let m=mir::lower(b"fn main(){print(1)}").unwrap();assert_eq!(saturate(&m,0).unwrap_err().code,"SRA001");}
#[test] fn malformed_trace(){let m=mir::lower(b"fn main(){defer{print(1)};print(2)}").unwrap();let mut trace=vec![];mir::run_exceptional_trace(&m,vec![],&mut trace).unwrap();audit_trace(&m,&trace,1_000_000).unwrap();trace[0].depth=0;assert_eq!(audit_trace(&m,&trace,1_000_000).unwrap_err().code,"MIR002");}
#[test] fn malformed_cleanup(){let mut m=mir::lower(b"fn main(){defer{print(1)};print(2)}").unwrap();let b=m.blocks.iter_mut().find(|b|matches!(b.term.as_ref(),Some(mir::Term::CleanupEnd))).unwrap();b.term=Some(mir::Term::Return);assert_eq!(saturate(&m,1_000_000).unwrap_err().code,"MIR002");}
#[test] fn managed_payload_trace(){
    let source=b"fn f()->List[Int]{defer{defer{print(1)}};return [42]}\nfn main(){let a=f();print(a[0])}";
    let m=mir::lower(source).unwrap();let r=saturate(&m,2_000_000).unwrap();assert!(r.main.returned);assert!(r.payload_checks>0);
    let mut trace=vec![];let mut out=vec![];mir::run_exceptional_trace(&m,&mut out,&mut trace).unwrap();audit_trace(&m,&trace,2_000_000).unwrap();
    let mut ast=vec![];aiplus::runtime::run(source,&mut ast).unwrap();assert_eq!(out,ast);assert_eq!(out,b"1\n42\n");
    let step=trace.iter_mut().find(|s|s.continuations.iter().any(|(_,r)|matches!(r,mir::CleanupReason::Return(Some(_))))).unwrap();step.managed_slots.clear();assert_eq!(audit_trace(&m,&trace,2_000_000).unwrap_err().code,"MIR002");
}
