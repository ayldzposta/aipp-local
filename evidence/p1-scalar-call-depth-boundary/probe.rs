use aiplus::exceptional_machine::PanicState;
use aiplus::mir::{self, Inst, PreparedMir, Value};
use aiplus::Diagnostic;
use std::{env, fs};

fn main() {
    let args: Vec<_> = env::args().collect();
    let admitted = args[2] == "62";
    let source = fs::read(&args[1]).unwrap();
    let program = mir::lower(&source).unwrap();
    let prepared = PreparedMir::new(&program).unwrap();
    prepared.prepare_metadata();

    let mut automatic = Vec::new();
    let mut general = Vec::new();
    let mut output = Vec::new();
    let mut trace = Vec::new();
    let status = prepared.run(&mut automatic);
    assert_eq!(prepared.run_general(&mut general), status);
    assert_eq!(mir::run_exceptional_trace(&program, &mut output, &mut trace), status);
    let expected = if admitted { b"1\n7\n".as_slice() } else { b"1\n".as_slice() };
    assert_eq!(automatic, expected);
    assert_eq!(general, expected);
    assert_eq!(output, expected);
    assert_eq!(trace.iter().map(|step| step.depth).max(), Some(64));

    let last = trace.last().unwrap();
    let transfers: Vec<_> = trace.iter().filter_map(|step| step.return_transfer).collect();
    if admitted {
        assert_eq!(status, Ok(()));
        assert_eq!(last.terminal, Some(PanicState::Finished));
        assert_eq!(last.resource_failure, None);
        assert_eq!(transfers.len(), 63);
        assert!(transfers.iter().all(|transfer| transfer.4 == Value::Int(7)));
    } else {
        assert_eq!(status, Err(Diagnostic {
            code: "RUN004", start: 45, end: 54, message: "call depth limit",
        }));
        assert_eq!(last.terminal, None);
        assert_eq!(last.resource_failure, Some("RUN004"));
        assert_eq!(last.depth, 64);
        assert!(matches!(
            program.blocks[last.block].instructions.get(last.instruction),
            Some(Inst::Invoke(_, _, _, (45, 54))),
        ));
        assert!(transfers.is_empty());
    }
    println!(
        "counter={} max_depth=64 trace_rows={} transfers={} terminal={:?} failure={:?} diagnostic={:?}",
        args[2], trace.len(), transfers.len(), last.terminal, last.resource_failure, status.err(),
    );
}
