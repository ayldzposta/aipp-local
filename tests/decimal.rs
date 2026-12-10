use aiplus::runtime::run;
fn output(s:&str)->String{let mut out=vec![];run(s.as_bytes(),&mut out).unwrap();String::from_utf8(out).unwrap()}
#[test]fn exact_add(){assert_eq!(output("fn main(){print(0.1d+0.2d);print(1.20d==1.2d)}"),"0.3\ntrue\n");}
#[test]fn multiply(){assert_eq!(output("fn main(){print(2.5d*3);print(3*2.5d);print(-2.5d)}"),"7.5\n7.5\n-2.5\n");}
#[test]fn division(){assert_eq!(output("fn main(){print(1d/8d);print(-1d/8d)}"),"0.125\n-0.125\n");}
#[test]fn nonterminating_rounded(){assert_eq!(output("fn main(){print(1d/3d);print(2d/3d)}"),"0.3333333333333333333333333333333333\n0.6666666666666666666666666666666667\n");}
#[test]fn zero_rejected(){assert_eq!(run(b"fn main(){print(1d/0d)}",vec![]).unwrap_err().code,"RUN002");}

use aiplus::decimal::Decimal;
fn d(s:&str)->Decimal{Decimal::parse(s).unwrap()}
#[test]fn ties_even(){assert_eq!(d("12345678901234567890123456789012345d"),d("12345678901234567890123456789012340d"));assert_eq!(d("12345678901234567890123456789012355d"),d("12345678901234567890123456789012360d"));}
#[test]fn subnormal(){assert_eq!(d("5e-6177d"),d("0d"));assert_eq!(d("15e-6177d"),d("2e-6176d"));assert_eq!(d("1e-6176d").arithmetic("/",d("2d")),Some(d("0d")));}
#[test]fn exponent_bounds(){assert!(Decimal::parse("1e6145d").is_none());assert!(d("9.999999999999999999999999999999999e6144d").arithmetic("*",d("2d")).is_none());assert_eq!(d("1e6144d").arithmetic("-",d("1e6144d")),Some(d("0d")));}
#[test]fn wide_intermediate(){assert_eq!(d("9999999999999999999999999999999999d").arithmetic("*",d("9999999999999999999999999999999999d")),Some(d("9.999999999999999999999999999999998e67d")));}
#[test]fn wide_alignment(){assert_eq!(d("1e6144d").arithmetic("+",d("1e-6176d")),Some(d("1e6144d")));}
#[test]fn exponent_literal(){assert_eq!(output("fn main(){print(1e-6176d);print(1e6144d)}"),"1e-6176\n1e6144\n");}
#[test]fn reference_corpus(){for line in include_str!("decimal_reference.tsv").lines(){let p:Vec<_>=line.split('\t').collect();let actual=d(p[0]).arithmetic(p[1],d(p[2]));let expected=if p[3]=="ERROR"{None}else{Some(d(p[3]))};assert_eq!(actual,expected,"{}",line);}}
#[test]fn boundary_carry(){assert!(Decimal::parse("9.9999999999999999999999999999999995e6144d").is_none());}
#[test]fn negative_subnormal_tie(){assert_eq!(d("-15e-6177d"),d("-2e-6176d"));assert_eq!(d("-5e-6177d"),d("0d"));}
