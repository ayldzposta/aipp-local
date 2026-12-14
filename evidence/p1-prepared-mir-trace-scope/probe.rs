use aiplus::exceptional_machine::{audit_trace, PanicState};
use aiplus::mir::{self, PreparedMir, Value};
use aiplus::Diagnostic;

fn diagnostic(result: Result<(), Diagnostic>) -> Option<(&'static str, usize, usize, &'static str)> {
    result.err().map(|err| (err.code, err.start, err.end, err.message))
}

struct Case {
    name: &'static str,
    source: &'static str,
    output: &'static [u8],
    terminal: PanicState,
    transfers: &'static [Value],
}

fn check(case: &Case) {
    let program = mir::lower(case.source.as_bytes()).unwrap();
    let prepared = PreparedMir::new(&program).unwrap();
    let mut automatic = Vec::new();
    let status = diagnostic(prepared.run(&mut automatic));

    prepared.prepare_metadata();
    let mut general = Vec::new();
    assert_eq!(diagnostic(prepared.run_general(&mut general)), status, "{}", case.name);
    assert_eq!(general, automatic, "{}", case.name);
    assert_eq!(general, case.output, "{}", case.name);

    let mut traced = Vec::new();
    let mut trace = Vec::new();
    assert_eq!(
        diagnostic(mir::run_exceptional_trace(&program, &mut traced, &mut trace)),
        status,
        "{}",
        case.name
    );
    assert_eq!(traced, general, "{}", case.name);
    assert_eq!(trace.last().unwrap().terminal.as_ref(), Some(&case.terminal), "{}", case.name);
    assert_eq!(
        status.map(|diagnostic| diagnostic.0),
        if case.terminal == PanicState::Finished { None } else { Some("RUN006") },
        "{}",
        case.name
    );

    let values: Vec<_> = trace.iter()
        .filter_map(|step| step.return_transfer.as_ref().map(|transfer| transfer.4))
        .collect();
    assert_eq!(values, case.transfers, "{}", case.name);
    audit_trace(&program, &trace, 200_000).unwrap();
    println!(
        "{} scalar_fast_eligible={} steps={} max_depth={} terminal={:?} transfers={:?} status={:?}",
        case.name, prepared.is_scalar(), trace.len(),
        trace.iter().map(|step| step.depth).max().unwrap(),
        case.terminal, values, status
    );
}

fn main() {
    for case in [
        Case {
            name: "scalar-loop",
            source: "fn main(){var x=1;while x<3{print(x);x+=1}}",
            output: b"1\n2\n", terminal: PanicState::Finished, transfers: &[],
        },
        Case {
            name: "nested-scalar-return",
            source: "fn inner(x:Int)->Int{return x+1}\nfn outer(x:Int)->Int{return inner(x)+1}\nfn main(){print(outer(5))}",
            output: b"7\n", terminal: PanicState::Finished, transfers: &[Value::Int(6), Value::Int(7)],
        },
        Case {
            name: "nested-cleanup-return",
            source: "fn f()->Int{defer{print(1)};return 7}\nfn main(){defer{print(2)};print(f())}",
            output: b"1\n7\n2\n", terminal: PanicState::Finished, transfers: &[Value::Int(7)],
        },
        Case {
            name: "nested-panic",
            source: "fn f(){defer{print(1)};panic(\"first\")}\nfn main(){defer{print(2)};f()}",
            output: b"1\n2\n", terminal: PanicState::Unhandled, transfers: &[],
        },
        Case {
            name: "nested-double-panic",
            source: "fn f(){defer{print(1);panic(\"second\")};panic(\"first\")}\nfn main(){defer{print(2)};f()}",
            output: b"1\n", terminal: PanicState::Aborted, transfers: &[],
        },
    ] {
        check(&case);
    }
}
