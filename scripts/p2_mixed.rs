// Use the source lowerer so that propagation has a verified Result branch.
fn mixed_program(mask: usize, n: usize) -> Mir {
    let mut source = String::new();
    for k in (0..n).rev() {
        let action = if k + 1 == n {
            "let a=[s,s]".to_string()
        } else {
            format!("f{}()", k + 1)
        };
        let exit = if mask & (1 << k) == 0 {
            "return Err(s)"
        } else {
            "let r:Result[String,String]=Err(s);let x=r?;print(99);return Ok(x)"
        };
        source.push_str(&format!(
            "fn f{k}()->Result[String,String]{{let s=\"v{k}\";defer{{{action}}};{exit}}}\n"
        ));
    }
    source.push_str("fn main(){let c=\"caller\";f0();print(c)}");
    lower(source.as_bytes()).unwrap()
}

fn reason_code(reason: CleanupReason) -> (usize, usize) {
    match reason {
        CleanupReason::Return(Some(v)) => (0, v),
        CleanupReason::ResultPropagation(v) => (1, v),
        _ => panic!("unexpected cleanup"),
    }
}

fn mixed_case(mask: usize, n: usize, dispatch: usize, mode: usize) {
    let mut m = mixed_program(mask, n);
    let mut base = vec![];
    run_exceptional_trace(&m, &mut vec![], &mut base).unwrap();
    let costs: Vec<_> = base
        .iter()
        .flat_map(|s| s.resource_events.iter().map(|r| r.charge))
        .collect();
    let count = costs.len() - 1;
    let target = base
        .iter()
        .rposition(|s| !s.allocations.is_empty())
        .unwrap();
    let pad = m.slots.len();
    m.slots.push(Type::Int);
    m.blocks[0].instructions.splice(
        0..0,
        vec![Inst::Const(pad, Value::Int(0)); dispatch - 1 - target],
    );
    verify(&m).unwrap();
    let objects = count + usize::from(mode == 1 || mode == 3);
    let bytes = costs.iter().sum::<usize>() - usize::from(mode == 1 || mode == 2);
    let _guard = FrsLimits::set(objects, Some(bytes));
    let (mut t, mut out) = (vec![], vec![]);
    let result = run_exceptional_trace(&m, &mut out, &mut t);
    let fail = mode != 3;
    if fail {
        assert_eq!(result.unwrap_err().code, "RUN004");
        assert_eq!(dispatch, t.len());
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
    assert_eq!(s.depth, n + 1);
    assert_eq!(s.payload_values.len(), n);
    assert_eq!(s.safepoints.len(), 1 + usize::from(fail));
    let ids: Vec<_> = t[..i]
        .iter()
        .flat_map(|s| s.allocations.iter().map(|a| a.handle))
        .collect();
    assert_eq!(ids.len(), count);
    let id = |h| ids.iter().position(|x| *x == h).unwrap();
    let mut bindings = vec![];
    for (&f, slots) in s.frame_ids.iter().zip(&s.frame_handles) {
        for &(v, h) in slots {
            bindings.push((f, v, id(h)));
        }
    }
    let mut pending = vec![];
    for (k, &(f, r, v, x)) in s.payload_values.iter().enumerate() {
        let level = k + 1;
        assert_eq!(s.frame_ids[level], f);
        assert_eq!(s.resume_ids[level], [r]);
        let active = t[..=i]
            .iter()
            .rev()
            .find(|step| step.frame_ids.last() == Some(&f))
            .unwrap();
        let [(_, reason)] = active.continuations.as_slice() else {
            panic!("missing continuation")
        };
        let (kind, slot) = reason_code(*reason);
        assert_eq!(slot, v);
        assert_eq!(kind, (mask >> k) & 1);
        let h = handle(&x).unwrap();
        assert!(s.frame_handles[level].contains(&(v, h)));
        pending.push((f, r, v, id(h), kind));
    }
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
            // The suspended caller's last dispatch must be this callee's Invoke.
            let call = t[..i]
                .iter()
                .rev()
                .find(|step| step.frame_ids.last() == Some(&p))
                .unwrap();
            let Inst::Invoke(Some(dst), ..) = m.blocks[call.block].instructions[call.instruction]
            else {
                panic!("missing suspended call")
            };
            assert_eq!(dst, d);
            assert_eq!(s.frame_ids[call.depth], f);
            (f, p, id(handle(&x).unwrap()))
        })
        .collect();
    let [a] = s.allocation_attempts.as_slice() else {
        panic!("attempt count")
    };
    assert_eq!(a.pressure, fail);
    assert_eq!(a.handle.is_some(), !fail);
    let Inst::List(dst, _) = m.blocks[s.block].instructions[s.instruction] else {
        panic!("expected list")
    };
    assert_eq!(
        s.rollback,
        fail.then_some(crate::resource_accounting::Rollback {
            destination: dst,
            before: None,
            after: None
        })
    );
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
    bad[i].payload_values.swap(0, n - 1);
    reject(&bad);
    let mut bad = t.clone();
    let q = mask.trailing_zeros() as usize;
    bad[i].payload_values[q].3 = Value::Managed(ids[pending[q].3 - 1]);
    reject(&bad);
    for &(f, _, slot, obj, kind) in &pending {
        let j = t[..=i]
            .iter()
            .rposition(|step| step.frame_ids.last() == Some(&f))
            .unwrap();
        let mut bad = t.clone();
        bad[j].continuations[0].1 = if kind == 0 {
            CleanupReason::ResultPropagation(slot)
        } else {
            CleanupReason::Return(Some(slot))
        };
        reject(&bad);
        for k in 0..s.safepoints.len() {
            let mut bad = t.clone();
            bad[i].safepoints[k].roots.retain(|h| *h != ids[obj]);
            reject(&bad);
        }
    }
    if fail {
        let mut bad = t.clone();
        bad[i].return_transfer = Some((1, 0, 0, None, s.payload_values[0].3));
        reject(&bad);
    }
    let cause = match report.rejected {
        None => 0,
        Some(PressureCause::ObjectLimit) => 1,
        Some(PressureCause::ByteLimit) => 2,
        Some(PressureCause::Both) => 3,
    };
    println!("MIX {n} {} {mode} {mask} {objects} {bytes} {cause} {} {} {} | {bindings:?} | {pending:?} | {events:?} | {writes:?} | {costs:?}",s.sequence,a.before,a.after_collection.unwrap(),a.after.unwrap());
}

#[test]
fn mixed_replay() {
    for (n, mask) in [(2, 1), (2, 2), (3, 2), (3, 5)] {
        for dispatch in [256, 512] {
            for mode in 0..4 {
                mixed_case(mask, n, dispatch, mode);
            }
        }
    }
}

// Only the second build calls this observer. Read actual frame reasons and
// heap contents at both sites, including the failure exit before unwind.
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
    let mut mask = 0usize;
    let mut seen = 0;
    for (level, frame) in stack.enumerate() {
        seen += 1;
        assert_eq!(frame.id, step.frame_ids[level]);
        for &(slot, h) in &step.frame_handles[level] {
            assert_eq!(frame.slots[slot], Some(Value::Managed(h)));
            assert!(event.roots.contains(&h) && event.survivors.contains(&h));
            heap.get(Value::Managed(h)).unwrap();
        }
        for (k, c) in frame.resumes.iter().enumerate() {
            let (kind, slot) = reason_code(c.reason);
            mask |= kind << (level - 1);
            let value = frame.slots[slot].unwrap();
            let Payload::Wrap(tag, Some(inner)) = heap.get(value).unwrap() else {
                panic!("missing wrapper")
            };
            assert_eq!(tag, "Err");
            let Payload::Text(text) = heap.get(*inner).unwrap() else {
                panic!("missing error text")
            };
            assert_eq!(text, &format!("v{}", level - 1));
            assert!(event
                .graph
                .contains(&(handle(&value).unwrap(), vec![handle(inner).unwrap()])));
            payloads.push((frame.id, frame.resume_ids[k], slot, value));
        }
    }
    assert_eq!(seen, step.depth);
    assert_eq!(payloads, step.payload_values);
    println!(
        "POST {} {} {} {} {}",
        step.sequence,
        pressure,
        seen,
        payloads.len(),
        mask
    );
}
