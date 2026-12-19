// The final attempt either targets the interrupted list or targets a
// fresh slot one frame later, after the deepest frame has been popped.
#[test]
fn retry_replay() {
    retry_matrix(false);
}

#[test]
fn combined_replay() {
    retry_matrix(true);
}

fn retry_matrix(combined: bool) {
    for (n, mask) in [(3, 2), (3, 5), (4, 5), (4, 10)] {
        for primary in [2, 6] {
            for mode in 0..4 {
                retry_case(n, mask, primary, mode, combined, false);
            }
        }
    }
}

fn retry_case(n: usize, mask: usize, primary: usize, mode: usize, combined: bool, paired: bool) {
    use crate::resource_accounting::{Ledger, Rollback};
    let mut m = interrupted_program(n, mask, 0, primary);
    let mut base = vec![];
    run_exceptional_trace(&m, &mut vec![], &mut base).unwrap_err();
    let init = base.iter().rfind(|s| !s.allocations.is_empty()).unwrap();
    let f = n - usize::from(mode == 3);
    let target = base
        .iter()
        .find(|s| {
            s.pending
                && s.frame_ids.last() == Some(&f)
                && matches!(s.continuations.last(), Some((_, CleanupReason::Unwind)))
        })
        .unwrap();
    assert_eq!(target.instruction, 0);
    let dst = if mode == 3 {
        let i = m.slots.len();
        m.slots.extend([Type::Int, Type::List(Box::new(Type::Int))]);
        m.blocks[target.block].instructions.splice(
            0..0,
            [
                Inst::Const(i, Value::Int(0)),
                Inst::List(i + 1, vec![i; 64]),
            ],
        );
        i + 1
    } else {
        let op = m.blocks[init.block].instructions[init.instruction].clone();
        let Inst::List(d, _) = op else { panic!() };
        m.blocks[target.block].instructions.insert(0, op);
        d
    };
    verify(&m).unwrap();
    // Calibrate the request using an unrestricted execution on this ABI.
    let mut reference = vec![];
    let original = run_exceptional_trace(&m, &mut vec![], &mut reference).unwrap_err();
    assert_eq!(
        original.code,
        if primary == 2 { "RUN002" } else { "RUN006" }
    );
    let mut costs: Vec<_> = reference
        .iter()
        .flat_map(|s| s.resource_events.iter().map(|r| r.charge))
        .collect();
    let cost = costs.pop().unwrap();
    let count = costs.len();
    let kept_count = if mode == 3 {
        count - 3 - ((mask >> (n - 1)) & 1)
    } else {
        count
    };
    let bytes = costs[..kept_count].iter().sum::<usize>() + cost - usize::from(mode != 0);
    assert!(bytes >= costs.iter().sum());
    let objects = count + usize::from(mode == 1);
    if combined {
        // Pad only the fallback, preserving the pre-fault allocation ordinals.
        let pad = m.slots.len();
        m.slots.push(Type::Int);
        let count = 255 - target.sequence - usize::from(mode == 3);
        m.blocks[target.block]
            .instructions
            .splice(0..0, vec![Inst::Const(pad, Value::Int(0)); count]);
        verify(&m).unwrap();
    }
    // The identical MIR runs again below with a one-byte shortfall.
    if paired {
        check_fit(&m, n, mask, primary, dst, &costs, bytes + 1, cost);
    }
    let _guard = FrsLimits::set(objects, Some(bytes));
    let (mut t, mut out) = (vec![], vec![]);
    assert_eq!(
        run_exceptional_trace(&m, &mut out, &mut t)
            .unwrap_err()
            .code,
        "RUN004"
    );
    let layout = accounting_layout();
    let check = |trace: &[_]| prc_check(&m, trace, &out, layout, 20_000_000);
    let report = check(&t).unwrap();
    crate::p2_joint::failure::verify(&m, &t, &out, report.rejected.unwrap());
    if mode == 3 {
        // Increase the retained caller payload by one handle width. Reduce
        // the dead list's spare edge capacity by exactly one slot.
        crate::p2_joint::gc_balance::offset_case(
            &m,
            &t,
            &out,
            3 + usize::from(combined),
            (0, count - 1),
            layout.handle_bytes as isize,
            true,
        );
    }
    let cause = match report.rejected.unwrap() {
        PressureCause::ObjectLimit => 1,
        PressureCause::ByteLimit => 2,
        PressureCause::Both => 3,
    };
    let s = t.last().unwrap();
    assert!(
        s.pending
            && s.terminal.is_none()
            && matches!(s.continuations.last(), Some((_, CleanupReason::Unwind)))
    );
    assert_eq!(s.frame_ids.last(), Some(&f));
    assert_eq!(s.resource_failure, Some("RUN004"));
    assert_eq!(s.allocation_failure, Some(AllocationFailure::Capacity));
    assert!(t.iter().all(|x| x.return_transfer.is_none()));
    let [a] = s.allocation_attempts.as_slice() else {
        panic!()
    };
    let e = match (combined, s.safepoints.as_slice()) {
        (false, [pressure]) => pressure,
        (true, [periodic, pressure]) => {
            assert_eq!(s.sequence, 255);
            assert!(t[..255].iter().all(|x| x.safepoints.is_empty()));
            assert!(!periodic.pressure && periodic.temporary.is_empty());
            assert!(pressure
                .temporary
                .iter()
                .all(|h| periodic.roots.contains(h)));
            assert!(pressure
                .roots
                .iter()
                .eq(periodic.roots.iter().chain(&pressure.temporary)));
            // Temporary roots change visit order. Preserve each ordered child list.
            let mut graph = periodic.graph.clone();
            for node in &pressure.graph {
                let i = graph.iter().position(|v| v == node).unwrap();
                graph.swap_remove(i);
            }
            assert!(graph.is_empty());
            assert_eq!(pressure.temporary, a.edges);
            pressure
        }
        _ => panic!("wrong collection count"),
    };
    assert!(
        e.pressure
            && a.pressure
            && a.handle.is_none()
            && s.allocations.is_empty()
            && s.resource_events.is_empty()
    );
    assert_eq!(Ledger::new(layout).charge(a.request).unwrap(), cost);
    assert_eq!(
        s.ownership_events
            .iter()
            .map(|v| v.state)
            .collect::<Vec<_>>(),
        [Ownership::Created, Ownership::Protected, Ownership::Aborted]
    );
    let ids: Vec<_> = t
        .iter()
        .flat_map(|x| x.allocations.iter().map(|a| a.handle))
        .collect();
    assert_eq!(ids.len(), count);
    let id = |h| ids.iter().position(|x| *x == h).unwrap();
    let old = (mode != 3).then_some(Value::Managed(ids[count - 1]));
    assert_eq!(
        s.rollback,
        Some(Rollback {
            destination: dst,
            before: old,
            after: old
        })
    );
    let slot = |x: Option<Value>| x.map_or(0, |v| 1 + id(handle(&v).unwrap()));
    let r = s.rollback.unwrap();
    let first = &t[init.sequence];
    assert_eq!(first.payload_values.len(), n);
    assert_eq!(s.payload_values, first.payload_values[..f - 1]);
    let mut pending = vec![];
    for &(frame, reg, v, x) in &s.payload_values {
        let active = t[..=init.sequence]
            .iter()
            .rev()
            .find(|x| x.frame_ids.last() == Some(&frame))
            .unwrap();
        let kind = match active.continuations.last().unwrap().1 {
            CleanupReason::Return(Some(slot)) if slot == v => 0,
            CleanupReason::ResultPropagation(slot) if slot == v => 1,
            _ => panic!(),
        };
        let h = handle(&x).unwrap();
        assert!(s.frame_handles[frame].contains(&(v, h)));
        pending.push((frame, reg, id(h), kind));
    }
    let mut roots: Vec<_> = e.roots.iter().copied().map(id).collect();
    roots.sort_unstable();
    roots.dedup();
    let mut live: Vec<_> = e.survivors.iter().copied().map(id).collect();
    live.sort_unstable();
    let temp: Vec<_> = e.temporary.iter().copied().map(id).collect();
    let mut edges = vec![];
    for (h, cs) in &e.graph {
        for c in cs {
            edges.push((id(*h), id(*c)));
        }
    }
    edges.sort_unstable();
    let printed: Vec<usize> = std::str::from_utf8(&out)
        .unwrap()
        .lines()
        .map(|x| x.parse().unwrap())
        .collect();
    if combined {
        let mut first_live: Vec<_> = s.safepoints[0].survivors.iter().copied().map(id).collect();
        first_live.sort_unstable();
        let phases: Vec<_> = s
            .safepoints
            .iter()
            .map(|x| usize::from(x.pressure))
            .collect();
        println!("PAIR {} | {phases:?} | {first_live:?}", s.sequence);
    }
    for mutation in 0..if combined { 12 } else { 7 } {
        let mut bad = t.clone();
        let last = bad.last_mut().unwrap();
        match mutation {
            0 => last.rollback = None,
            1 => last.rollback.as_mut().unwrap().after = Some(s.payload_values[0].3),
            2 => last.allocation_attempts[0].after = Some(a.after.unwrap() + cost),
            3 => last.payload_values.clear(),
            4 => last.safepoints[0]
                .survivors
                .retain(|h| *h != handle(&s.payload_values[0].3).unwrap()),
            5 => last.return_transfer = Some((1, 0, 0, None, s.payload_values[0].3)),
            6 => last.ownership_events.last_mut().unwrap().state = Ownership::Committed(ids[0]),
            7 => last.safepoints.swap(0, 1),
            8 => {
                last.safepoints.remove(0);
            }
            9 => {
                last.safepoints.pop();
            }
            10 => last.safepoints[1]
                .survivors
                .retain(|h| *h != handle(&s.payload_values[0].3).unwrap()),
            _ => last.allocation_attempts[0].before += 1,
        }
        assert!(check(&bad).is_err(), "mutation {mutation}");
    }
    let sequence = s.sequence;
    println!("RETRY {n} {mask} {primary} {mode} {f} {sequence} {objects} {bytes} {cost} {cause} {} {} {} {} {} | {pending:?} | {roots:?} | {edges:?} | {live:?} | {temp:?} | {costs:?} | {printed:?}",a.before,a.after_collection.unwrap(),a.after.unwrap(),slot(r.before),slot(r.after));
}

#[test]
fn fit_replay() {
    for (n, mask) in [(3, 2), (3, 5), (4, 5), (4, 10)] {
        for primary in [2, 6] {
            retry_case(n, mask, primary, 3, true, true);
        }
    }
}

fn check_fit(
    m: &Mir,
    n: usize,
    mask: usize,
    primary: usize,
    dst: usize,
    costs: &[usize],
    limit: usize,
    cost: usize,
) {
    use crate::exceptional_machine::PanicState;
    let _limits = FrsLimits::set(costs.len(), Some(limit));
    let (mut t, mut out) = (vec![], vec![]);
    let err = run_exceptional_trace(m, &mut out, &mut t).unwrap_err();
    assert_eq!(err.code, if primary == 2 { "RUN002" } else { "RUN006" });
    let check =
        |trace: &[_]| crate::semantic_correspondence::tac_check_history(m, trace, &out, 20_000_000);
    check(&t).unwrap();
    let mut budget = 20_000_000;
    crate::resource_accounting::audit_tokens(m, &t, &mut budget).unwrap();
    let report = crate::resource_accounting::audit_runtime_attempts(&t, 20_000_000).unwrap();
    assert_eq!(crate::p2_joint::verify(m, &t, &out).attempts, report);
    crate::p2_joint::gc_balance::offset_case(m, &t, &out, 5, (0, costs.len() - 1), -1, false);
    assert_eq!(
        (report.committed, report.rejected, report.bytes),
        (costs.len() + 1, 0, limit)
    );
    assert!(t
        .iter()
        .all(|s| s.return_transfer.is_none() && s.rollback.is_none()));
    let last = t.last().unwrap();
    assert_eq!(last.terminal, Some(PanicState::Unhandled));
    assert!(last.frame_handles.is_empty() && last.payload_values.is_empty());
    let i = 255;
    let s = &t[i];
    assert!(s.pending && matches!(s.continuations.last(), Some((_, CleanupReason::Unwind))));
    assert_eq!(s.frame_ids.last(), Some(&(n - 1)));
    assert_eq!(t.iter().map(|x| x.safepoints.len()).sum::<usize>(), 1);
    let [e] = s.safepoints.as_slice() else {
        panic!()
    };
    let [a] = s.allocation_attempts.as_slice() else {
        panic!()
    };
    assert!(!e.pressure && !a.pressure && e.temporary.is_empty());
    assert!(s.resource_failure.is_none() && s.allocation_failure.is_none());
    let h = a.handle.unwrap();
    assert_eq!(s.resource_events[0].charge, cost);
    assert_eq!(a.before + cost, limit);
    assert_eq!(a.after_collection, Some(a.before));
    assert_eq!(a.after, Some(limit));
    assert_eq!(
        s.ownership_events
            .iter()
            .map(|x| x.state)
            .collect::<Vec<_>>(),
        [
            Ownership::Created,
            Ownership::Committed(h),
            Ownership::Transferred {
                handle: h,
                destination: dst
            }
        ]
    );
    let next = &t[i + 1];
    assert!(next.frame_handles[n - 1].contains(&(dst, h)));
    let init = t[..i].iter().rfind(|x| !x.allocations.is_empty()).unwrap();
    assert_eq!(init.payload_values.len(), n);
    assert_eq!(s.payload_values, init.payload_values[..n - 2]);
    assert_eq!(next.payload_values, s.payload_values);
    let ids: Vec<_> = t[..i]
        .iter()
        .flat_map(|x| x.allocations.iter().map(|a| a.handle))
        .collect();
    assert_eq!(ids.len(), costs.len());
    assert!(!ids.contains(&h));
    let id = |x| ids.iter().position(|v| *v == x).unwrap();
    let mut pending = vec![];
    for &(frame, reg, slot, v) in &s.payload_values {
        let obj = handle(&v).unwrap();
        assert!(next.frame_handles[frame].contains(&(slot, obj)));
        assert!(e.roots.contains(&obj) && e.survivors.contains(&obj));
        pending.push((frame, reg, id(obj)));
    }
    let mut roots: Vec<_> = e.roots.iter().copied().map(id).collect();
    roots.sort_unstable();
    roots.dedup();
    let mut live: Vec<_> = e.survivors.iter().copied().map(id).collect();
    live.sort_unstable();
    let mut edges = vec![];
    for (x, cs) in &e.graph {
        for c in cs {
            edges.push((id(*x), id(*c)));
        }
    }
    edges.sort_unstable();
    let printed: Vec<usize> = std::str::from_utf8(&out)
        .unwrap()
        .lines()
        .map(|x| x.parse().unwrap())
        .collect();
    for mutation in 0..7 {
        let mut bad = t.clone();
        match mutation {
            0 => {
                let mut fake = e.clone();
                fake.pressure = true;
                bad[i].safepoints.push(fake);
            }
            1 => bad[i].allocation_attempts[0].after = Some(limit - 1),
            2 => bad[i + 1].payload_values.clear(),
            3 => {
                bad[i].rollback = Some(crate::resource_accounting::Rollback {
                    destination: dst,
                    before: None,
                    after: None,
                })
            }
            4 => bad[i].ownership_events.last_mut().unwrap().state = Ownership::Aborted,
            5 => bad[i].return_transfer = Some((1, 0, 0, None, s.payload_values[0].3)),
            _ => bad[i].safepoints.clear(),
        }
        match mutation {
            1 => assert!(
                crate::resource_accounting::audit_runtime_attempts(&bad, 20_000_000).is_err()
            ),
            4 => {
                let mut b = 20_000_000;
                assert!(crate::resource_accounting::audit_tokens(m, &bad, &mut b).is_err());
            }
            _ => assert!(check(&bad).is_err(), "mutation {mutation}"),
        }
    }
    println!("FIT {n} {mask} {primary} {} {limit} {cost} {} {} {} | {pending:?} | {roots:?} | {edges:?} | {live:?} | {costs:?} | {printed:?}",s.sequence,a.before,a.after_collection.unwrap(),a.after.unwrap());
}
