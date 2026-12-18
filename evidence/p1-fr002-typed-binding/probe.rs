use aiplus::{ir, mir, parser, runtime, semantic, semantic::Type};

fn binding(node: &ir::Hir) -> Option<&ir::Hir> {
    if node.kind == "binding" {
        return Some(node);
    }
    node.children.iter().find_map(binding)
}

fn check_int(name: &str, source: &[u8], expected: i64, output: &[u8]) {
    let program = semantic::typed_ir(parser::parse(source).unwrap()).unwrap();
    let initializer = binding(&program.root).unwrap().children.last().unwrap();
    assert_eq!(initializer.ty, Some(Type::Int));
    assert_eq!(initializer.text.parse::<i64>().unwrap(), expected);
    let lowered = mir::lower(source).unwrap();
    assert!(lowered.blocks.iter().flat_map(|block| &block.instructions).any(|instruction| {
        matches!(instruction, mir::Inst::Const(slot, mir::Value::Int(value))
            if lowered.slots[*slot] == Type::Int && *value == expected)
    }));
    let mut interpreter = Vec::new();
    runtime::run(source, &mut interpreter).unwrap();
    let mut verified = Vec::new();
    mir::PreparedMir::new(&lowered).unwrap().run_general(&mut verified).unwrap();
    assert_eq!(interpreter, output);
    assert_eq!(verified, output);
    println!("case={name} hir_type=Int mir_constant={expected} stdout={output:?}");
}

fn check_refusal(name: &str, source: &[u8], token: &str, code: &str, message: &str) {
    let diagnostic = semantic::typed_ir(parser::parse(source).unwrap()).unwrap_err();
    assert_eq!(diagnostic.code, code);
    assert_eq!(diagnostic.message, message);
    assert_eq!(&source[diagnostic.start..diagnostic.end], token.as_bytes());
    let mut output = Vec::new();
    assert_eq!(runtime::run(source, &mut output).unwrap_err(), diagnostic);
    assert!(output.is_empty());
    assert_eq!(mir::lower(source).unwrap_err(), diagnostic);
    println!("case={name} stage=semantic code={code} span={}..{} message={message:?} stdout=[]",
             diagnostic.start, diagnostic.end);
}

fn main() {
    check_int("registered", include_bytes!("../../conformance/source/type_ok.aipp"), 1, b"");
    check_int("max", b"fn main(){let x:Int=9223372036854775807;print(x)}", i64::MAX, b"9223372036854775807\n");
    check_refusal("one-above-max", b"fn main(){let x:Int=9223372036854775808;print(x)}",
                  "9223372036854775808", "SEM010", "integer literal out of range");
}
