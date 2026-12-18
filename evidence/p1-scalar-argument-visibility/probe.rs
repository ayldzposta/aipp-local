use aiplus::{
    exceptional_machine::{PanicState, TraceStep}, independent_exceptional, mir, runtime,
    semantic_correspondence,
};

struct Observation {
    program: mir::Mir,
    trace: Vec<TraceStep>,
    output: Vec<u8>,
}

fn observe(argument: i64, result: &str, expected: &[u8]) -> Observation {
    let source = format!(
        "fn choose(x:Int)->Int{{return {result}}}\nfn main(){{print(choose({argument}))}}"
    );
    let program = mir::lower(source.as_bytes()).unwrap();
    let mut interpreted = Vec::new();
    runtime::run(source.as_bytes(), &mut interpreted).unwrap();
    let mut output = Vec::new();
    mir::PreparedMir::new(&program).unwrap().run_general(&mut output).unwrap();
    assert_eq!(interpreted, output);
    assert_eq!(output, expected);

    let mut traced = Vec::new();
    let mut trace = Vec::new();
    mir::run_exceptional_trace(&program, &mut traced, &mut trace).unwrap();
    assert_eq!(traced, output);
    assert_eq!(trace.last().unwrap().terminal, Some(PanicState::Finished));
    assert!(trace.iter().any(|step| step.frame_ids.len() == 2));
    independent_exceptional::audit(&program, &trace, &output, 200_000).unwrap();
    semantic_correspondence::audit(&program, &trace, &output, 200_000).unwrap();
    Observation { program, trace, output }
}

fn check_swapped_traces(left: &Observation, right: &Observation, transfer_accepted: bool) {
    for (own, other) in [(left, right), (right, left)] {
        // Keep the expected output fixed to isolate the effect of swapping the trace.
        independent_exceptional::audit(&own.program, &other.trace, &own.output, 200_000)
            .unwrap();
        let result = semantic_correspondence::audit(&own.program, &other.trace, &own.output, 200_000);
        assert_eq!(result.is_ok(), transfer_accepted);
    }
}

fn main() {
    let left = observe(17, "3", b"3\n");
    let right = observe(29, "3", b"3\n");
    assert_eq!(left.trace, right.trace);
    check_swapped_traces(&left, &right, true);
    println!("unused argument: values=17,29 output=3\\n identical_trace_rows={} swapped_trace_accepted_by_both_audits=true", left.trace.len());

    let left = observe(17, "x", b"17\n");
    let right = observe(29, "x", b"29\n");
    let transferred = |observation: &Observation| {
        observation.trace.iter().find_map(|step| step.return_transfer.map(|transfer| transfer.4))
    };
    assert_eq!(transferred(&left), Some(mir::Value::Int(17)));
    assert_eq!(transferred(&right), Some(mir::Value::Int(29)));
    for (left_step, right_step) in left.trace.iter().zip(&right.trace) {
        let mut projected = right_step.clone();
        projected.return_transfer = left_step.return_transfer;
        assert_eq!(*left_step, projected);
    }
    check_swapped_traces(&left, &right, false);
    println!("returned argument: output=17\\n,29\\n only_return_transfer_differs=true control_audit_accepts_swap=true transfer_audit_rejects_swap=true");
}
