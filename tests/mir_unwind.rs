use aiplus::{mir,runtime};
fn both(s:&str,expected:&str,code:&str){let mut a=vec![];let mut b=vec![];let x=runtime::run(s.as_bytes(),&mut a).unwrap_err();let y=mir::run(&mir::lower(s.as_bytes()).unwrap(),&mut b).unwrap_err();assert_eq!(a,expected.as_bytes());assert_eq!(a,b);assert_eq!(x.code,code);assert_eq!((x.code,x.start,x.end,x.message),(y.code,y.start,y.end,y.message));}
#[test]fn panic_defer(){both("fn main(){defer{print(1)};print(1/0)}","1\n","RUN002");}
#[test]fn panic_frames(){both("fn f(){defer{print(2)};panic(\"first\")}\nfn main(){defer{print(1)};f()}","2\n1\n","RUN006");}
#[test]fn panic_double(){both("fn f(){defer{print(2)};defer{panic(\"second\")};panic(\"first\")}\nfn main(){defer{print(1)};f()}","","RUN006");}
#[test]fn assert_cleanup(){both("fn main(){defer{print(1)};assert(false)}","1\n","RUN006");}
#[test]fn panic_normal_defer(){both("fn main(){defer{print(1)};defer{panic(\"first\")}}","1\n","RUN006");}
#[test]fn panic_gc_roots(){both("fn main(){let keep=[[42]];defer{print(keep[0][0])};defer{var i=0;while i<5500{let x=[[i]];i+=1}};print(1/0)}","42\n","RUN002");}
#[test]fn cleanup_underflow_rejected(){let mut m=mir::lower(b"fn main(){}").unwrap();m.blocks[0].instructions.push(mir::Inst::PopCleanup);assert_eq!(mir::verify(&m).unwrap_err().code,"MIR002");}
