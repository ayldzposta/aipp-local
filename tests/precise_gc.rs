use aiplus::{mir,runtime};
fn both(s:&str,expected:&str){let mut a=vec![];let mut b=vec![];runtime::run(s.as_bytes(),&mut a).unwrap();mir::run(&mir::lower(s.as_bytes()).unwrap(),&mut b).unwrap();assert_eq!(a,expected.as_bytes());assert_eq!(a,b);}
#[test]fn loop_live(){both("fn main(){let keep=[42];var i=0;while i<5500{let x=[[i]];i+=1};print(keep[0])}","42\n");}
#[test]fn branch_live(){both("fn main(){let a=[42];let b=[7];if true{print(a[0])}else{print(b[0])}}","42\n");}
#[test]fn call_live(){both("fn f()->Int{var i=0;while i<5500{let x=[[i]];i+=1};return 7}\nfn main(){let a=[42];print(f());print(a[0])}","7\n42\n");}
#[test]fn cleanup_live(){both("fn main(){let a=[42];defer{print(a[0])};var i=0;while i<5500{let x=[[i]];i+=1}}","42\n");}
#[test]fn overwrite_live(){both("fn main(){var a=[1];var i=0;while i<5500{a=[i];i+=1};print(a[0])}","5499\n");}
