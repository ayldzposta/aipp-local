#[test]
fn unwind_replay() {
    for (n, mask) in [(3, 2), (3, 5), (4, 5), (4, 10)] {
        for second in [0, 2] {
            for primary in [2, 6] {
                for pressure in [false, true] {
                    unwind_case(n, mask, second, primary, pressure);
                }
            }
        }
    }
}

fn unwind_case(n: usize, mask: usize, second: usize, primary: usize, pressure: bool) {
    use crate::exceptional_machine::PanicState;
    let mut m = interrupted_program(n, mask, second, primary);
    let mut base = vec![];
    run_exceptional_trace(&m, &mut vec![], &mut base).unwrap_err();
    let count = base.iter().map(|s| s.allocations.len()).sum();
    let start = base
        .iter()
        .rposition(|s| !s.allocations.is_empty())
        .unwrap();
    let pad = m.slots.len();
    m.slots.push(Type::Int);
    let mut offset = 255 - start;
    m.blocks[0]
        .instructions
        .splice(0..0, vec![Inst::Const(pad, Value::Int(0)); offset]);
    for f in (2..=n).rev() {
        let s = base
            .iter()
            .find(|s| {
                s.pending
                    && s.frame_ids.last() == Some(&f)
                    && matches!(s.continuations.last(), Some((_, CleanupReason::Unwind)))
            })
            .unwrap();
        assert_eq!(s.instruction, 0);
        let ops = &mut m.blocks[s.block].instructions;
        if pressure && f == n - 1 {
            offset += 2;
            let dst = m.slots.len();
            m.slots.push(Type::List(Box::new(Type::Int)));
            ops.splice(
                0..0,
                [Inst::Const(pad, Value::Int(0)), Inst::List(dst, vec![pad])],
            );
        } else {
            let extra =
                511 + 256 * (n - f - usize::from(pressure && f < n - 1)) - s.sequence - offset;
            ops.splice(0..0, vec![Inst::Const(pad, Value::Int(0)); extra]);
            offset += extra;
        }
    }
    verify(&m).unwrap();
    let _limits = FrsLimits::set(count, None);
    let (mut t, mut out) = (vec![], vec![]);
    let err = run_exceptional_trace(&m, &mut out, &mut t).unwrap_err();
    let budget = 20_000_000;
    let check =
        |trace: &[_]| crate::semantic_correspondence::tac_check_history(&m, trace, &out, budget);
    check(&t).unwrap();
    let mut b = budget;
    crate::resource_accounting::audit_tokens(&m, &t, &mut b).unwrap();
    crate::resource_accounting::audit_runtime_attempts(&t, budget).unwrap();
    crate::p2_joint::verify(&m, &t, &out);
    let last = t.last().unwrap();
    assert!(last.payload_values.is_empty() && last.frame_handles.is_empty());
    assert!(t.iter().all(|s| s.return_transfer.is_none()));
    let aborted = match last.terminal.unwrap() {
        PanicState::Unhandled => false,
        PanicState::Aborted => true,
        _ => panic!(),
    };
    let error = match err.code {
        "RUN002" => 2,
        "RUN006" => 6,
        _ => panic!(),
    };
    let printed: Vec<usize> = std::str::from_utf8(&out)
        .unwrap()
        .lines()
        .map(|v| v.parse().unwrap())
        .collect();
    let ids: Vec<_> = t[..=255]
        .iter()
        .flat_map(|s| s.allocations.iter().map(|a| a.handle))
        .collect();
    assert_eq!(ids.len(), count);
    let id = |h| ids.iter().position(|x| *x == h).unwrap();
    let saved = &t[255].payload_values;
    assert_eq!(saved.len(), n);
    assert_eq!(t[255].safepoints.len(), 1);
    let mut remaining = n;
    for s in t.iter().skip(256).filter(|s| !s.safepoints.is_empty()) {
        let [e] = s.safepoints.as_slice() else {
            panic!()
        };
        let f = remaining;
        remaining -= 1;
        assert!(s.pending && matches!(s.continuations.last(), Some((_, CleanupReason::Unwind))));
        assert_eq!(s.frame_ids.last(), Some(&f));
        assert_eq!(s.payload_values, saved[..remaining]);
        assert!(e.temporary.is_empty());
        if e.pressure {
            assert!(s.allocation_attempts[0].handle.is_some());
        }
        let mut pending = vec![];
        for &(frame, r, slot, v) in &s.payload_values {
            let h = handle(&v).unwrap();
            assert!(s.frame_handles[frame].contains(&(slot, h)));
            assert_eq!(s.payload_values, t[s.sequence + 1].payload_values);
            let active = t[..=255]
                .iter()
                .rev()
                .find(|x| x.frame_ids.last() == Some(&frame))
                .unwrap();
            let kind = match active.continuations.last().unwrap().1 {
                CleanupReason::Return(Some(x)) if x == slot => 0,
                CleanupReason::ResultPropagation(x) if x == slot => 1,
                _ => panic!(),
            };
            pending.push((frame, r, id(h), kind));
        }
        let mut roots: Vec<_> = e.roots.iter().copied().map(id).collect();
        roots.sort_unstable();
        roots.dedup();
        let mut live: Vec<_> = e.survivors.iter().copied().map(id).collect();
        live.sort_unstable();
        let mut edges = vec![];
        for (h, cs) in &e.graph {
            for c in cs {
                edges.push((id(*h), id(*c)));
            }
        }
        edges.sort_unstable();
        let i = s.sequence;
        for mutation in 0..4 {
            let mut bad = t.clone();
            let step = &mut bad[i];
            let obj = handle(&saved[0].3).unwrap();
            match mutation {
                0 => step.safepoints[0].roots.retain(|x| *x != obj),
                1 => step.safepoints[0].survivors.retain(|x| *x != obj),
                2 => step.payload_values.push(saved[remaining]),
                _ => step.safepoints.clear(),
            }
            assert!(check(&bad).is_err());
        }
        println!("GC {n} {mask} {second} {primary} {} {f} {i} {} {error} {aborted} | {pending:?} | {roots:?} | {edges:?} | {live:?} | {printed:?}",pressure as usize,e.pressure as usize);
    }
    assert_eq!(remaining, 1);
}

// Used only by the second disposable build, immediately after collection.
#[allow(dead_code)]
pub(super) fn check_saved<'a, const P: bool>(
    step: &crate::exceptional_machine::TraceStep,
    stack: impl Iterator<Item = &'a Frame>,
    heap: &ManagedHeap<P>,
    pressure: bool,
) {
    if !step.pending {
        return;
    }
    let e = step.safepoints.last().unwrap();
    assert_eq!(pressure, e.pressure);
    let mut pending = vec![];
    let mut mask = 0usize;
    for (i, frame) in stack.enumerate() {
        assert_eq!(frame.id, step.frame_ids[i]);
        for (k, c) in frame.resumes.iter().enumerate() {
            let (slot, kind) = match c.reason {
                CleanupReason::Unwind => {
                    assert_eq!(i + 1, step.depth);
                    continue;
                }
                CleanupReason::Return(Some(v)) => (v, 0usize),
                CleanupReason::ResultPropagation(v) => (v, 1usize),
                _ => panic!(),
            };
            mask |= kind << (i - 1);
            let v = frame.slots[slot].unwrap();
            let Payload::Wrap(tag, Some(child)) = heap.get(v).unwrap() else {
                panic!()
            };
            assert_eq!(tag, "Err");
            let Payload::Text(text) = heap.get(*child).unwrap() else {
                panic!()
            };
            assert_eq!(text, &format!("v{}", i - 1));
            assert!(e
                .graph
                .contains(&(handle(&v).unwrap(), vec![handle(child).unwrap()])));
            pending.push((frame.id, frame.resume_ids[k], slot, v));
        }
    }
    assert_eq!(pending, step.payload_values);
    println!(
        "POST {} {} {} {}",
        step.sequence,
        pressure as usize,
        pending.len(),
        mask
    );
}
