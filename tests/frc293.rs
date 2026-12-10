use aiplus::decimal::Decimal;
#[test] fn independent_decimal_corpus(){
 for line in include_str!("frc_decimal_reference.tsv").lines(){
  let p:Vec<_>=line.split('\t').collect();
  let a=Decimal::parse(p[0]).unwrap();let b=Decimal::parse(p[2]).unwrap();
  let expected=if p[3]=="ERROR"{None}else{Some(Decimal::parse(p[3]).unwrap())};
  assert_eq!(a.arithmetic(p[1],b),expected,"{}",line);
 }
}
