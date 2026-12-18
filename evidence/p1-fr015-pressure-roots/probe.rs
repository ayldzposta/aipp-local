use aiplus::{exceptional_machine::TraceStep, mir, resource, safepoint_audit};

fn observe(program: &mir::Mir, reserved: usize) -> Vec<TraceStep> {
    resource::with_shared_budget(reserved, || {
        let mut output = Vec::new();
        let mut trace = Vec::new();
        mir::run_exceptional_trace(program, &mut output, &mut trace).unwrap();
        assert_eq!(output, b"42\n");
        trace
    }).unwrap()
}

fn main() {
    const ONE_MIB: usize = 1024 * 1024;
    let mut program = mir::lower(b"fn main(){let dead=\"x\";let child=[42];let parent=[child];print(parent[0][0])}").unwrap();
    let block = &mut program.blocks[0].instructions;
    let Some(mir::Inst::Text(destination, _)) = block.first() else { panic!("expected initial text"); };
    let destination = *destination;
    block.splice(..1, (0..63).map(|_| mir::Inst::Text(destination, "x".repeat(ONE_MIB))));

    let calibration = observe(&program, 0);
    let attempts: Vec<_> = calibration.iter().flat_map(|step| &step.allocation_attempts).collect();
    assert_eq!(attempts.len(), 65);
    assert!(attempts.iter().all(|attempt| !attempt.pressure && attempt.handle.is_some()));
    let final_charge = attempts.last().unwrap().after.unwrap();
    drop(calibration);

    // Change the scoped budget by one byte while keeping the verified MIR fixed.
    let reserved = 64 * ONE_MIB - final_charge;
    let immediately_fits = observe(&program, reserved);
    assert_eq!(immediately_fits.iter().flat_map(|step| &step.safepoints).count(), 0);
    drop(immediately_fits);
    let mut trace = observe(&program, reserved + 1);
    let handles: Vec<_> = trace.iter().flat_map(|step| &step.allocations)
        .map(|allocation| allocation.handle).collect();
    let [dead @ .., child, parent] = handles.as_slice() else { panic!("expected text and list allocations"); };
    assert_eq!(dead.len(), 63);
    let (child, parent) = (*child, *parent);
    let mut observed = trace.iter().enumerate()
        .flat_map(|(index, step)| step.safepoints.iter().map(move |event| (index, event)));
    let (index, event) = observed.next().unwrap();
    assert!(observed.next().is_none());
    assert!(event.pressure);
    assert_eq!(event.temporary, [child]);
    assert_eq!(event.survivors, [child]);
    assert!(dead.iter().all(|handle| !event.roots.contains(handle)));
    let allocation = &trace[index].allocations[0];
    assert_eq!(allocation.handle, parent);
    assert_eq!(allocation.edges, [child]);
    let attempt = &trace[index].allocation_attempts[0];
    assert!(attempt.before > attempt.after_collection.unwrap());
    assert_eq!(safepoint_audit::audit(&program, &trace, 20_000_000).unwrap(), 1);
    println!("fit_reserved_bytes={reserved} pressure_reserved_bytes={} before={} after_collection={} child={child:?} parent={parent:?}",
             reserved + 1, attempt.before, attempt.after_collection.unwrap());

    trace[index].safepoints[0].temporary.clear();
    assert!(safepoint_audit::audit(&program, &trace, 20_000_000).is_err());
    resource::with_shared_budget(reserved + 1, || {
        let mut output = Vec::new();
        mir::PreparedMir::new(&program).unwrap().run_general(&mut output).unwrap();
        assert_eq!(output, b"42\n");
    }).unwrap();
    println!("pressure_events=1 prospective_child_survived=true absent_temporary_rejected=true general_stdout=42\\n");
}
