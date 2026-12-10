use aiplus::{ir::{self,Hir},semantic::{self,Type},parser,mir,runtime};
fn program()->ir::TypedProgram{semantic::typed_ir(parser::parse(b"fn id[T](x:T)->T{return x}\nfn main(){print(id(1))}").unwrap()).unwrap()}
fn call(n:&mut Hir)->Option<&mut Hir>{if n.instance.is_some(){return Some(n)}for c in &mut n.children{if let Some(x)=call(c){return Some(x)}}None}
#[test]fn missing_rewrite(){let mut p=program();call(&mut p.root).unwrap().instance=None;assert!(ir::verify(&p).is_err());}
#[test]fn wrong_return(){let mut p=program();call(&mut p.root).unwrap().ty=Some(Type::Bool);assert!(ir::verify(&p).is_err());}
#[test]fn wrong_argument(){let mut p=program();call(&mut p.root).unwrap().children[1].ty=Some(Type::Bool);assert!(ir::verify(&p).is_err());}
#[test]fn symbolic_body(){let mut p=program();p.specializations[0].body.ty=Some(Type::Named("T".into()));assert!(ir::verify(&p).is_err());}
#[test]fn duplicate_signature(){let mut p=program();p.signatures.push(p.signatures[0].clone());assert!(ir::verify(&p).is_err());}
#[test]fn layout_closure(){let l=semantic::aggregate_layouts(b"struct Inner[T]{value:T}\nstruct Outer[T]{items:List[Inner[T]]}\nfn main(){let x:Outer[Int]=Outer{items:[]}}").unwrap();assert!(l.iter().any(|x|x.ty==Type::Aggregate("Inner".into(),vec![Type::Int])));}
#[test]fn recursive_layout(){let l=semantic::aggregate_layouts(b"struct Link[T]{next:Link[T]?}\nfn main(){let x:Link[Int]=Link{next:none}}").unwrap();assert_eq!(l.len(),1);}
#[test]fn nested_concrete(){let s=b"fn id[T](x:T)->T{return x}\nfn wrap[T](x:T)->List[T]{return [id(x)]}\nfn main(){print(wrap(42)[0]);print(wrap(true)[0])}";let mut a=vec![];let mut b=vec![];runtime::run(s,&mut a).unwrap();mir::run(&mir::lower(s).unwrap(),&mut b).unwrap();assert_eq!(a,b"42\ntrue\n");assert_eq!(a,b);}
