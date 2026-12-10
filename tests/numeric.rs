use aiplus::runtime::run;
#[test] fn float64(){let mut out=vec![];run(b"fn main(){let x:Float64=1.5;print(x*2.0==3.0)}",&mut out).unwrap();assert_eq!(out,b"true\n");}
#[test] fn ieee_zero(){let mut out=vec![];run(b"fn main(){let x=0.0/0.0;print(x!=x)}",&mut out).unwrap();assert_eq!(out,b"true\n");}
#[test] fn float32(){let mut out=vec![];run(b"fn main(){let x:Float32=1.5;print(x*2.0==x+x)}",&mut out).unwrap();assert_eq!(out,b"true\n");}
#[test] fn byte(){let mut out=vec![];run(b"fn main(){let x:Byte=250;print(x+5)}",&mut out).unwrap();assert_eq!(out,b"255\n");}
#[test] fn byte_overflow(){assert_eq!(run(b"fn main(){let x:Byte=255;print(x+1)}",vec![]).unwrap_err().code,"RUN002");}
