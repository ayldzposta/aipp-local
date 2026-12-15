use aiplus::{exceptional_machine::PanicState, mir, runtime};

struct Case {
    name: &'static str,
    source: &'static str,
    output: &'static str,
    diagnostic: Option<&'static str>,
    terminal: PanicState,
}

fn main() {
    let cases = [
        Case { name: "scalar", source: "fn main(){print(42)}", output: "42\n", diagnostic: None, terminal: PanicState::Finished },
        Case { name: "call_return", source: "fn f(a:Int)->Int{return a}\nfn main(){print(f(42))}", output: "42\n", diagnostic: None, terminal: PanicState::Finished },
        Case { name: "normal_cleanup", source: "fn main(){defer{print(1)};defer{print(2)};print(3)}", output: "3\n2\n1\n", diagnostic: None, terminal: PanicState::Finished },
        Case { name: "nested_panic", source: "fn f(){defer{print(2)};panic(\"x\")}\nfn main(){defer{print(1)};f()}", output: "2\n1\n", diagnostic: Some("RUN006"), terminal: PanicState::Unhandled },
        Case { name: "double_panic", source: "fn main(){defer{print(1)};defer{panic(\"y\")};panic(\"x\")}", output: "", diagnostic: Some("RUN006"), terminal: PanicState::Aborted },
        Case { name: "result_cleanup", source: "fn f()->Result[Int,String]{return Err(\"bad\")}\nfn g()->Result[Int,String]{defer{print(2)};let x=f()?;return Ok(x)}\nfn main(){g();print(3)}", output: "2\n3\n", diagnostic: None, terminal: PanicState::Finished },
    ];
    for case in cases {
        let source = case.source.as_bytes();
        let mut ast = Vec::new();
        let ast_error = runtime::run(source, &mut ast).err().map(|e| e.code);
        let ir = mir::lower(source).unwrap();
        let plan = mir::PreparedMir::new(&ir).unwrap();
        let mut dispatched = Vec::new();
        let dispatch_error = plan.run(&mut dispatched).err().map(|e| e.code);
        let mut general = Vec::new();
        let general_error = plan.run_general(&mut general).err().map(|e| e.code);
        let mut traced = Vec::new();
        let mut history = Vec::new();
        let trace_error = mir::run_exceptional_trace(&ir, &mut traced, &mut history).err().map(|e| e.code);
        let terminal = history.last().and_then(|row| row.terminal);
        for (output, error) in [
            (&ast, ast_error), (&dispatched, dispatch_error),
            (&general, general_error), (&traced, trace_error),
        ] {
            assert_eq!(output, case.output.as_bytes(), "{}", case.name);
            assert_eq!(error, case.diagnostic, "{}", case.name);
        }
        assert_eq!(terminal, Some(case.terminal), "{}", case.name);
        println!("{} scalar={} stdout={:?} code={:?} terminal={:?} PASS", case.name, plan.is_scalar(), case.output, trace_error, terminal);
    }
}
