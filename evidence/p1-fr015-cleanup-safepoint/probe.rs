use aiplus::{exceptional_machine::PanicState, mir, safepoint_audit, semantic_correspondence};
use std::collections::HashSet;

fn main() {
    let source = format!(
        "fn f()->List[Int]{{let dead=[99];defer{{{}}};return [42]}}\n\
         fn main(){{let keep=[7];let answer=f();print(keep[0]);print(answer[0])}}\n",
        "print(0);".repeat(130)
    );
    let program = mir::lower(source.as_bytes()).unwrap();
    let mut output = Vec::new();
    let mut trace = Vec::new();
    mir::run_exceptional_trace(&program, &mut output, &mut trace).unwrap();
    let expected = format!("{}7\n42\n", "0\n".repeat(130));
    assert_eq!(output, expected.as_bytes());
    assert_eq!(trace.last().unwrap().terminal, Some(PanicState::Finished));
    let mut general = Vec::new();
    mir::PreparedMir::new(&program).unwrap().run_general(&mut general).unwrap();
    assert_eq!(general, output);
    let handles: Vec<_> = trace.iter().flat_map(|step| &step.allocations)
        .map(|allocation| allocation.handle).collect();
    let &[caller, unused, payload] = handles.as_slice() else {
        panic!("expected three allocations, got {handles:?}");
    };
    let observed: Vec<_> = trace.iter().filter(|step| !step.payload_values.is_empty())
        .flat_map(|step| step.safepoints.iter().map(move |event| (step, event))).collect();
    assert_eq!(observed.len(), 1);
    let (step, event) = observed[0];
    assert_eq!(step.depth, 2);
    assert!(step.frame_handles[0].iter().any(|&(_, handle)| handle == caller));
    assert!(step.payload_values.iter().any(|value| value.3 == mir::Value::Managed(payload)));
    assert!(!event.pressure);
    assert!(event.temporary.is_empty());
    let expected_roots = HashSet::from([caller, unused, payload]);
    assert_eq!(event.roots.iter().copied().collect::<HashSet<_>>(), expected_roots);
    assert_eq!(event.survivors.iter().copied().collect::<HashSet<_>>(), expected_roots);
    let count = safepoint_audit::audit(&program, &trace, 20_000_000).unwrap();
    semantic_correspondence::audit_roots(&program, &trace, &output, 20_000_000).unwrap();

    let mut missing_payload = event.clone();
    missing_payload.roots.retain(|handle| *handle != payload);
    missing_payload.survivors.retain(|handle| *handle != payload);
    missing_payload.graph.retain(|(handle, _)| *handle != payload);
    assert!(safepoint_audit::verify_event(&missing_payload, &[caller, payload], &mut 20_000_000).is_err());
    println!("periodic_cleanup_sequence={} frame_depth={} total_events={count}", step.sequence, step.depth);
    println!("caller={caller:?} cleanup_unused={unused:?} return_payload={payload:?} roots_and_survivors={}", event.survivors.len());
    println!("missing_payload_rejected=true general_output_matches=true terminal=Finished");
}
