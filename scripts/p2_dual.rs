// Appended to p2_pressure.rs in the isolated test build.
fn dual_case(dispatch: usize, depth: usize, mode: usize) {
    let mut m = program(depth, mode >= 3, mode == 4);
    let mut base = vec![];
    run_exceptional_trace(&m, &mut vec![], &mut base).unwrap();
    let costs: Vec<_> = base
        .iter()
        .flat_map(|s| s.resource_events.iter().map(|r| r.charge))
        .collect();
    let count = costs.len() - 1;
    let index = base
        .iter()
        .rposition(|s| !s.allocations.is_empty())
        .unwrap();
    let pad = dispatch - 1 - index;
    let slot = m.slots.len();
    m.slots.push(Type::Int);
    // Place padding before all allocations. The earlier sweep at 256 for
    // the 512 case therefore has an empty heap.
    m.blocks[0]
        .instructions
        .splice(0..0, vec![Inst::Const(slot, Value::Int(0)); pad]);
    verify(&m).unwrap();
    let exact = costs[..=depth].iter().sum::<usize>() + costs[count];
    let objects = count + usize::from(matches!(mode, 1 | 3 | 6));
    let bytes = match mode {
        0 | 5 | 6 => exact,
        7 => costs.iter().sum(),
        _ => exact - 1,
    };
    let _limits = FrsLimits::set(objects, Some(bytes));
    let layout = accounting_layout();
    let (mut t, mut out) = (vec![], vec![]);
    let result = run_exceptional_trace(&m, &mut out, &mut t);
    let dual = mode < 5;
    if dual {
        assert_eq!(result.unwrap_err().code, "RUN004");
        assert_eq!(t.len(), dispatch);
    } else {
        result.unwrap();
    }
    let budget = 20_000_000;
    let report = prc_check(&m, &t, &out, layout, budget).unwrap();
    if let Some(cause) = report.rejected {
        crate::p2_joint::failure::verify(&m, &t, &out, cause);
    } else {
        crate::p2_joint::verify(&m, &t, &out);
    }
    let used = budget - report.remaining_budget;
    assert_eq!(
        prc_check(&m, &t, &out, layout, used)
            .unwrap()
            .remaining_budget,
        0
    );
    assert!(matches!(
        prc_check(&m, &t, &out, layout, used - 1),
        Err(crate::semantic_correspondence::Failure::BudgetExceeded(_))
    ));
    let i = dispatch - 1;
    let s = &t[i];
    assert_eq!(s.sequence, i);
    assert_eq!(
        t.iter().map(|step| step.safepoints.len()).sum::<usize>(),
        dispatch / 256 + usize::from(dual)
    );
    if dispatch == 512 {
        let early = &t[255].safepoints[0];
        assert!(!early.pressure && early.survivors.is_empty() && early.temporary.is_empty());
    }
    let ids: Vec<_> = t[..i]
        .iter()
        .flat_map(|s| s.allocations.iter().map(|a| a.handle))
        .collect();
    assert_eq!(ids.len(), count);
    let id = |h| ids.iter().position(|x| *x == h).unwrap();
    let dest = depth + 1;
    let entry = s.frame_handles[0]
        .iter()
        .find(|(v, _)| *v == dest)
        .map_or(0, |(_, h)| id(*h) + 1);
    let [a] = s.allocation_attempts.as_slice() else {
        panic!("attempt count")
    };
    assert_eq!(s.safepoints.len(), 1 + usize::from(dual));
    assert_eq!(a.pressure, dual);
    assert_eq!(a.handle.is_some(), !dual);
    assert_eq!(s.rollback.is_some(), dual);
    let (before, after) = if let Some(r) = s.rollback {
        assert_eq!(r.destination, dest);
        let code = |v| match v {
            None => 0,
            Some(Value::Managed(h)) => id(h) + 1,
            _ => panic!("scalar"),
        };
        assert_eq!(s.allocation_failure, Some(AllocationFailure::Capacity));
        assert!(s.allocations.is_empty());
        (code(r.before), code(r.after))
    } else {
        (0, 0)
    };
    let cause = match report.rejected {
        None => 0,
        Some(PressureCause::ObjectLimit) => 1,
        Some(PressureCause::ByteLimit) => 2,
        Some(PressureCause::Both) => 3,
    };
    let requests: Vec<_> = t[..=i]
        .iter()
        .flat_map(|x| {
            x.allocation_attempts
                .iter()
                .map(|r| (r.request.edge_capacity, r.request.payload_bytes))
        })
        .collect();
    let mut events = vec![];
    for (k, e) in s.safepoints.iter().enumerate() {
        assert_eq!(e.pressure, k == 1);
        let mut roots: Vec<_> = e.roots.iter().copied().map(id).collect();
        roots.sort_unstable();
        roots.dedup();
        let temp: Vec<_> = e.temporary.iter().copied().map(id).collect();
        let mut live: Vec<_> = e.survivors.iter().copied().map(id).collect();
        live.sort_unstable();
        let mut edges = vec![];
        for (h, children) in &e.graph {
            for c in children {
                edges.push((id(*h), id(*c)));
            }
        }
        edges.sort_unstable();
        events.push((usize::from(e.pressure), roots, temp, edges, live));
    }
    let reject = |bad: &[_]| assert!(prc_check(&m, bad, &out, layout, budget).is_err());
    let mut bad = t.clone();
    bad[i].safepoints.remove(0);
    reject(&bad);
    let mut bad = t.clone();
    bad[i].allocation_attempts[0].before += 1;
    reject(&bad);
    if dual {
        let mut bad = t.clone();
        bad[i].safepoints.swap(0, 1);
        reject(&bad);
        let mut bad = t.clone();
        bad[i].safepoints.pop();
        reject(&bad);
        let mut bad = t.clone();
        bad[i].safepoints[1].temporary.clear();
        reject(&bad);
        let mut bad = t.clone();
        bad[i].safepoints[1].survivors.retain(|h| *h != ids[0]);
        reject(&bad);
        let mut bad = t.clone();
        let rb = bad[i].rollback.as_mut().unwrap();
        rb.before = if mode == 3 {
            Some(Value::Managed(ids[dest]))
        } else {
            Some(Value::Managed(ids[0]))
        };
        rb.after = rb.before;
        reject(&bad);
    } else {
        let mut bad = t.clone();
        let mut extra = bad[i].safepoints[0].clone();
        extra.pressure = true;
        extra.temporary = a.edges.clone();
        bad[i].safepoints.push(extra);
        reject(&bad);
    }
    println!("DUAL {} {depth} {mode} {objects} {bytes} {} {} {entry} {} {} {} {} {} {cause} {before} {after} | {costs:?} | {requests:?} | {events:?}",
       s.sequence,layout.object_bytes,layout.handle_bytes,a.before,a.after_collection.unwrap(),a.after.unwrap(),a.handle.is_some(),s.rollback.is_some());
}
#[test]
fn dual_replay() {
    for dispatch in [256, 512] {
        for depth in [1, 2, 4] {
            for mode in 0..8 {
                dual_case(dispatch, depth, mode);
            }
        }
    }
}
