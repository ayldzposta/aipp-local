use aiplus::{mir,esl,cleanup_audit};
const LIMIT:usize=10_000_000;
fn ledger()->cleanup_audit::Ledger{let m=mir::lower(b"fn main(){defer{print(1)};defer{print(2)}}").unwrap();let mut t=vec![];let _=mir::run_exceptional_trace(&m,&mut vec![],&mut t);cleanup_audit::audit(&m,&t,LIMIT).unwrap()}
#[test]fn registration_substitution(){let mut l=ledger();assert!(cleanup_audit::validate_terminal(&l,&mut {LIMIT}).is_ok());l.instances[0].cleanup=l.instances[1].cleanup;assert!(cleanup_audit::validate_terminal(&l,&mut {LIMIT}).is_err());}
#[test]fn coordinated_site(){let mut l=ledger();l.instances[0].provenance.site.instruction+=1;l.instances[0].events[0].site.instruction+=1;assert!(cleanup_audit::validate_terminal(&l,&mut {LIMIT}).is_err());}
#[test]fn event_reason(){let mut l=ledger();l.instances[0].events[1].reason=Some(mir::CleanupReason::Unwind);assert!(cleanup_audit::validate_terminal(&l,&mut {LIMIT}).is_err());}
#[test]fn event_sequence(){let mut l=ledger();l.instances[0].events[1].sequence+=1;assert!(cleanup_audit::validate_terminal(&l,&mut {LIMIT}).is_err());}
#[test]fn canonical_recursive(){let m=mir::lower(b"fn f(n:Int)->Int{if n>0{return f(n-1)};return n}\nfn main(){print(f(3))}").unwrap();let a=esl::saturate(&m,LIMIT).unwrap();let b=esl::saturate_reference(&m,LIMIT).unwrap();assert!(esl::same_graph(&a,&b));assert!(esl::saturate(&m,0).is_err());}
