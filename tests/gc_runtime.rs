use aiplus::runtime::run;
fn output(s:&str)->String{let mut out=vec![];run(s.as_bytes(),&mut out).unwrap();String::from_utf8(out).unwrap()}
#[test] fn alias_survives(){assert_eq!(output("fn main(){var xs=[1,2];let ys=xs;xs=[3,4];print(ys[1])}"),"2\n");}
#[test] fn nested_list(){assert_eq!(output("fn main(){let xs=[[1,2],[3,4]];print(xs[1][0])}"),"3\n");}
#[test] fn call_temporary(){assert_eq!(output("fn f(xs:List[Int])->Int{return xs[0]}\nfn main(){print(f([42]))}"),"42\n");}
#[test] fn defer_root(){assert_eq!(output("fn main(){let xs=[42];defer{print(xs[0])};print(1)}"),"1\n42\n");}
#[test]fn allocation_pressure(){assert_eq!(output("fn main(){let keep=[42];for i in 0..11000{let x=[i]};print(keep[0])}"),"42\n");}
#[test]fn argument_survives_collection(){assert_eq!(output("fn churn()->Int{for i in 0..11000{let x=[i]};return 0}\nfn first(xs:List[Int],y:Int)->Int{return xs[0]}\nfn main(){print(first([42],churn()))}"),"42\n");}
#[test]fn return_survives_defer_collection(){assert_eq!(output("fn f()->List[Int]{defer{for i in 0..11000{let x=[i]}};return [42]}\nfn main(){let x=f();print(x[0])}"),"42\n");}
