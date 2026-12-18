use aiplus::{ir, mir, parser, runtime, semantic, semantic::Type};

fn expression<'a>(node: &'a ir::Hir, source: &str, spelling: &str) -> Option<&'a ir::Hir> {
    if node.ty.is_some() && &source[node.span.0..node.span.1] == spelling {
        return Some(node);
    }
    node.children.iter().find_map(|child| expression(child, source, spelling))
}

fn check_variant(spelling: &str, variant: &str, payload_count: usize) {
    let source = format!("struct P{{x:Int}}\nenum E{{A,B(Int)}}\nfn main(){{let p=P{{x:1}};let e:E={spelling};print(p.x)}}");
    let typed = semantic::typed_ir(parser::parse(source.as_bytes()).unwrap()).unwrap();
    assert_eq!(expression(&typed.root, &source, spelling).unwrap().ty, Some(Type::Named("E".into())));
    assert_eq!(expression(&typed.root, &source, "p.x").unwrap().ty, Some(Type::Int));

    let program = mir::lower(source.as_bytes()).unwrap();
    let variants: Vec<_> = program.blocks.iter().flat_map(|block| &block.instructions).filter_map(|instruction| {
        match instruction {
            mir::Inst::Enum(destination, name, args) => Some((destination, name, args)),
            _ => None,
        }
    }).collect();
    let &[(destination, name, args)] = variants.as_slice() else { panic!("expected one enum construction"); };
    assert_eq!(program.slots[*destination], Type::Named("E".into()));
    assert_eq!(name, variant);
    assert_eq!(args.len(), payload_count);
    assert!(args.iter().all(|slot| program.slots[*slot] == Type::Int));

    let mut interpreter = Vec::new();
    runtime::run(source.as_bytes(), &mut interpreter).unwrap();
    let mut general = Vec::new();
    mir::PreparedMir::new(&program).unwrap().run_general(&mut general).unwrap();
    assert_eq!(interpreter, b"1\n");
    assert_eq!(general, interpreter);
    println!("variant={spelling} hir_type=E mir_type=E payload_count={payload_count} field_stdout=1\\n");
}

fn main() {
    check_variant("E.B(1)", "B", 1);
    check_variant("E.A", "A", 0);

    let source = b"enum E{A,B(Int)}\nenum F{A,B(Int)}\nfn main(){let e:E=F.B(1);print(1)}";
    let error = semantic::typed_ir(parser::parse(source).unwrap()).unwrap_err();
    assert_eq!((error.code, error.start, error.end, error.message), ("SEM003", 52, 58, "type mismatch"));
    let mut output = Vec::new();
    assert_eq!(runtime::run(source, &mut output).unwrap_err(), error);
    assert!(output.is_empty());
    assert_eq!(mir::lower(source).unwrap_err(), error);
    println!("distinct_nominal=F expected=E code=SEM003 span=52..58 stdout_empty=true");
}
