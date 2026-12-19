use aiplus::{mir, runtime, safepoint_audit};

fn compare(source: &str, output: &[u8], trap: Option<&str>) -> mir::Mir {
    let mut interpreted = Vec::new();
    let expected = runtime::run(source.as_bytes(), &mut interpreted);
    assert_eq!(interpreted, output);
    if let Some(expr) = trap {
        let start = source.find(expr).unwrap();
        let e = expected.as_ref().unwrap_err();
        assert_eq!(
            (e.code, e.start, e.end),
            ("RUN002", start, start + expr.len())
        );
    } else {
        expected.as_ref().unwrap();
    }
    let program = mir::lower(source.as_bytes()).unwrap();
    let prepared = mir::PreparedMir::new(&program).unwrap();
    for general in [false, true] {
        let mut actual = Vec::new();
        let result = if general {
            prepared.run_general(&mut actual)
        } else {
            prepared.run(&mut actual)
        };
        assert_eq!(result, expected);
        assert_eq!(actual, output);
    }
    program
}

#[test]
fn discard_without_binding_copy() {
    let m = compare("fn main(){1;true;1d;\"x\";1+2;[1];[1][0]}", b"", None);
    assert!(!m
        .blocks
        .iter()
        .flat_map(|b| &b.instructions)
        .any(|i| matches!(i, mir::Inst::Copy(..))));
}

#[test]
fn evaluate_once_only_on_taken_paths() {
    compare("fn tap()->Int{print(4);return 2}\nfn main(){defer{print(7)};tap()+1;if false{tap()+1;1/0};false && (tap()==2);true || (1/0==0);print(9)}", b"4\n9\n7\n", None);
}

#[test]
fn preserve_traps_and_cleanup() {
    for expr in ["1/0", "[1][1]"] {
        compare(
            &format!("fn main(){{defer{{print(7)}};print(3);{expr};print(9)}}"),
            b"3\n7\n",
            Some(expr),
        );
    }
}

#[test]
fn discarded_list_dies_while_cleanup_root_survives() {
    let program = compare(
        "fn main(){[7];let kept=[42];defer{print(kept[0])};var i=0;while i<75{i+=1};print(i)}",
        b"75\n42\n",
        None,
    );
    let mut trace = Vec::new();
    let mut output = Vec::new();
    mir::run_exceptional_trace(&program, &mut output, &mut trace).unwrap();
    assert_eq!(output, b"75\n42\n");
    let handles: Vec<_> = trace
        .iter()
        .flat_map(|s| &s.allocations)
        .map(|a| a.handle)
        .collect();
    assert_eq!(handles.len(), 2);
    assert_eq!(
        safepoint_audit::audit(&program, &trace, 20_000_000).unwrap(),
        1
    );
    let event = trace.iter().flat_map(|s| &s.safepoints).next().unwrap();
    assert!(!event.roots.contains(&handles[0]));
    assert!(event.roots.contains(&handles[1]));
    assert_eq!(event.survivors, [handles[1]]);
}

#[test]
fn unsupported_expression_remains_rejected() {
    assert_eq!(mir::lower(b"fn main(){1.5}").unwrap_err().code, "MIR001");
}
