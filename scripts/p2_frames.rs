// Test-only extension of the pressure fixture. Each pending return owns a
// list produced by a finished helper. Its string child has no direct root.
fn frame_program(n: usize) -> Mir {
    let list = Type::List(Box::new(Type::String));
    let slots = vec![
        Type::String,
        list.clone(),
        list.clone(),
        Type::List(Box::new(list)),
        Type::Int,
    ];
    let invoke = |dst, target| Inst::Invoke(Some(dst), target, vec![], (0, 0));
    let block = |instructions, term| Block {
        instructions,
        term: Some(term),
    };
    let mut blocks = vec![
        block(
            vec![Inst::Text(0, "caller".into()), invoke(2, 2), Inst::Print(0)],
            Term::Return,
        ),
        block(
            vec![Inst::Text(0, "leaf".into()), Inst::List(1, vec![0, 0])],
            Term::ReturnValue(1),
        ),
    ];
    for level in 0..n {
        let start = blocks.len();
        let cleanup = start + 1;
        blocks.push(block(
            vec![invoke(1, 1), Inst::PushCleanup(cleanup)],
            Term::Jump(start + 2),
        ));
        let action = if level + 1 == n {
            Inst::List(3, vec![1, 1])
        } else {
            invoke(2, start + 3)
        };
        blocks.push(block(vec![action], Term::CleanupEnd));
        blocks.push(block(
            vec![Inst::RunCleanupExit(
                cleanup,
                CleanupReason::Return(Some(1)),
            )],
            Term::ReturnValue(1),
        ));
    }
    Mir { slots, blocks }
}

fn frame_case(n: usize, dispatch: usize, mode: usize) {
    let mut m = frame_program(n);
    verify(&m).unwrap();
    let mut base = vec![];
    run_exceptional_trace(&m, &mut vec![], &mut base).unwrap();
    let costs: Vec<_> = base
        .iter()
        .flat_map(|s| s.resource_events.iter().map(|r| r.charge))
        .collect();
    let count = 2 * n + 1;
    assert_eq!(costs.len(), count + 1);
    let index = base
        .iter()
        .rposition(|s| !s.allocations.is_empty())
        .unwrap();
    m.blocks[0].instructions.splice(
        0..0,
        vec![Inst::Const(4, Value::Int(0)); dispatch - 1 - index],
    );
    verify(&m).unwrap();
    let objects = count + usize::from(mode == 1 || mode == 3);
    let bytes = costs.iter().sum::<usize>() - usize::from(mode == 1 || mode == 2);
    let _limits = FrsLimits::set(objects, Some(bytes));
    let (mut t, mut out) = (vec![], vec![]);
    let result = run_exceptional_trace(&m, &mut out, &mut t);
    let fail = mode != 3;
    if fail {
        assert_eq!(result.unwrap_err().code, "RUN004");
        assert_eq!(t.len(), dispatch);
        assert!(out.is_empty());
    } else {
        result.unwrap();
        assert_eq!(out, b"caller\n");
    }
    let layout = accounting_layout();
    let budget = 20_000_000;
    let report = prc_check(&m, &t, &out, layout, budget).unwrap();
    if let Some(cause) = report.rejected {
        crate::p2_joint::failure::verify(&m, &t, &out, cause);
    } else {
        crate::p2_joint::verify(&m, &t, &out);
    }
    let i = dispatch - 1;
    let s = &t[i];
    assert_eq!(s.sequence, i);
    assert_eq!(s.depth, n + 1);
    assert_eq!(s.payload_values.len(), n);
    assert_eq!(s.safepoints.len(), 1 + usize::from(fail));
    assert_eq!(
        s.continuations.last().unwrap().1,
        CleanupReason::Return(Some(1))
    );
    assert_eq!(s.frame_handles.len(), s.frame_ids.len());
    let ids: Vec<_> = t[..i]
        .iter()
        .flat_map(|s| s.allocations.iter().map(|a| a.handle))
        .collect();
    assert_eq!(ids.len(), count);
    let id = |h| ids.iter().position(|x| *x == h).unwrap();
    let mut frames = vec![];
    for (&frame, slots) in s.frame_ids.iter().zip(&s.frame_handles) {
        for &(slot, h) in slots {
            frames.push((frame, slot, id(h)));
        }
    }
    let payloads: Vec<_> = s
        .payload_values
        .iter()
        .map(|&(f, r, v, x)| (f, r, v, id(handle(&x).unwrap())))
        .collect();
    let mut events = vec![];
    for e in &s.safepoints {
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
    let writes: Vec<_> = t[i..]
        .iter()
        .filter_map(|step| step.return_transfer)
        .map(|(f, p, d, prior, x)| {
            assert!(prior.is_none());
            (f, p, d, id(handle(&x).unwrap()))
        })
        .collect();
    let [a] = s.allocation_attempts.as_slice() else {
        panic!("missing attempt")
    };
    assert_eq!(a.pressure, fail);
    assert_eq!(a.handle.is_some(), !fail);
    assert_eq!(
        s.rollback,
        fail.then_some(crate::resource_accounting::Rollback {
            destination: 3,
            before: None,
            after: None
        })
    );
    assert_eq!(s.frame_ids.len(), n + 1);
    assert_eq!(s.resume_ids.len(), n + 1);
    for (k, &(f, r, v, x)) in s.payload_values.iter().enumerate() {
        assert_eq!(s.frame_ids[k + 1], f);
        assert_eq!(s.resume_ids[k + 1], [r]);
        assert!(s.frame_handles[k + 1].contains(&(v, handle(&x).unwrap())));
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
    let reject = |bad: &[_]| assert!(prc_check(&m, bad, &out, layout, budget).is_err());
    let mut bad = t.clone();
    bad[i].payload_values[0].3 = Value::Managed(ids[0]);
    reject(&bad);
    if n > 1 {
        let mut bad = t.clone();
        bad[i].payload_values.swap(0, n - 1);
        reject(&bad);
    }
    if fail {
        for event in 0..2 {
            for &h in &[ids[0], ids[2], ids[2 * n]] {
                let mut bad = t.clone();
                bad[i].safepoints[event].roots.retain(|x| *x != h);
                reject(&bad);
            }
            let mut bad = t.clone();
            bad[i].safepoints[event].survivors.retain(|h| *h != ids[1]);
            reject(&bad);
        }
        let mut bad = t.clone();
        bad[i].frame_handles[1].clear();
        reject(&bad);
        let mut bad = t.clone();
        bad[i].return_transfer = Some((1, 0, 2, None, Value::Managed(ids[2])));
        reject(&bad);
    } else {
        let mut bad = t.clone();
        bad.iter_mut()
            .rev()
            .find_map(|s| s.return_transfer.as_mut())
            .unwrap()
            .4 = Value::Managed(ids[0]);
        reject(&bad);
    }
    let cause = match report.rejected {
        None => 0,
        Some(PressureCause::ObjectLimit) => 1,
        Some(PressureCause::ByteLimit) => 2,
        Some(PressureCause::Both) => 3,
    };
    println!("FRAME {n} {} {mode} {objects} {bytes} {cause} {} {} {} | {frames:?} | {payloads:?} | {events:?} | {writes:?} | {costs:?}",s.sequence,a.before,a.after_collection.unwrap(),a.after.unwrap());
}
#[test]
fn frame_replay() {
    for n in [1, 2, 4] {
        for dispatch in [256, 512] {
            for mode in 0..4 {
                frame_case(n, dispatch, mode);
            }
        }
    }
}

// Called only by the second build, at the two post-collection sites.
#[allow(dead_code)]
pub(super) fn check_saved<'a, const P: bool>(
    step: &crate::exceptional_machine::TraceStep,
    stack: impl Iterator<Item = &'a Frame>,
    heap: &ManagedHeap<P>,
    pressure: bool,
) {
    let event = step.safepoints.last().unwrap();
    assert_eq!(event.pressure, pressure);
    let mut payloads = vec![];
    let mut seen = 0;
    for (level, frame) in stack.enumerate() {
        seen += 1;
        assert_eq!(frame.id, step.frame_ids[level]);
        for &(slot, h) in &step.frame_handles[level] {
            assert_eq!(frame.slots[slot], Some(Value::Managed(h)));
            assert!(event.roots.contains(&h) && event.survivors.contains(&h));
            assert!(heap.get(Value::Managed(h)).is_ok());
        }
        for (k, c) in frame.resumes.iter().enumerate() {
            let CleanupReason::Return(Some(slot)) = c.reason else {
                panic!("expected return")
            };
            payloads.push((
                frame.id,
                frame.resume_ids[k],
                slot,
                frame.slots[slot].unwrap(),
            ));
        }
    }
    assert_eq!(seen, step.depth);
    assert_eq!(payloads, step.payload_values);
    println!(
        "POST {} {} {} {}",
        step.sequence,
        pressure,
        seen,
        payloads.len()
    );
}
