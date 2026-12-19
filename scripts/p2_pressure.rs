// Included as a test module in a temporary copy of mir.rs. Only FrsLimits
// changes the limits. The allocator and all observation sites are unchanged.
use super::*;
use crate::resource_accounting::{AllocationFailure, Ownership, PressureCause};
use crate::semantic_correspondence::prc_check;

fn program(depth: usize, old: bool, cleanup: bool) -> Mir {
    let mut slots = vec![Type::String];
    let mut init = vec![Inst::Text(0, "leaf".into())];
    for i in 1..=depth + 1 {
        slots.push(Type::List(Box::new(slots[i - 1].clone())));
        if i <= depth {
            init.push(Inst::List(i, vec![i - 1, i - 1]));
        }
    }
    if old {
        init.push(Inst::List(depth + 1, vec![]));
    }
    let allocate = Inst::List(depth + 1, vec![depth, depth]);
    let blocks = if cleanup {
        init.push(Inst::PushCleanup(1));
        vec![
            Block {
                instructions: init,
                term: Some(Term::Jump(2)),
            },
            Block {
                instructions: vec![allocate],
                term: Some(Term::CleanupEnd),
            },
            Block {
                instructions: vec![Inst::RunCleanup(1)],
                term: Some(Term::Return),
            },
        ]
    } else {
        init.push(allocate);
        vec![Block {
            instructions: init,
            term: Some(Term::Return),
        }]
    };
    Mir { slots, blocks }
}

fn observe(depth: usize, mode: usize) {
    let old = mode >= 3;
    let cleanup = mode == 4;
    let m = program(depth, old, cleanup);
    verify(&m).unwrap();
    let mut base = vec![];
    run_exceptional_trace(&m, &mut vec![], &mut base).unwrap();
    let costs: Vec<_> = base
        .iter()
        .flat_map(|s| s.resource_events.iter().map(|r| r.charge))
        .collect();
    let count = depth + 1 + usize::from(old);
    assert_eq!(costs.len(), count + 1);
    let chain: usize = costs[..=depth].iter().sum();
    let exact = chain + costs[count];
    // With the dead destination removed the retry fits exactly, or misses by one.
    let (objects, bytes, cause) = match mode {
        0 => (count, exact, Some(PressureCause::ObjectLimit)),
        1 => (count + 1, exact - 1, Some(PressureCause::ByteLimit)),
        2 | 4 => (count, exact - 1, Some(PressureCause::Both)),
        3 => (count + 1, exact - 1, Some(PressureCause::ByteLimit)),
        5 => (count, exact, None),
        6 => (count + 1, exact, None),
        7 => (count, costs.iter().sum(), None),
        _ => unreachable!(),
    };
    let _limits = FrsLimits::set(objects, Some(bytes));
    let layout = accounting_layout();
    let (mut t, mut out) = (vec![], vec![]);
    let result = run_exceptional_trace(&m, &mut out, &mut t);
    if cause.is_some() {
        assert_eq!(result.unwrap_err().code, "RUN004");
    } else {
        result.unwrap();
    }
    let budget = 10_000_000;
    let report = prc_check(&m, &t, &out, layout, budget).unwrap();
    if let Some(cause) = report.rejected {
        crate::p2_joint::failure::verify(&m, &t, &out, cause);
    } else {
        crate::p2_joint::verify(&m, &t, &out);
    }
    assert_eq!(report.rejected, cause);
    let i = t.iter().position(|s| !s.safepoints.is_empty()).unwrap();
    let s = &t[i];
    assert_eq!(t.iter().map(|s| s.safepoints.len()).sum::<usize>(), 1);
    let e = &s.safepoints[0];
    let a = &s.allocation_attempts[0];
    assert!(e.pressure && a.pressure);
    let ids: Vec<_> = t[..i]
        .iter()
        .flat_map(|s| s.allocations.iter().map(|a| a.handle))
        .collect();
    assert_eq!(ids.len(), count);
    let id = |h| ids.iter().position(|k| *k == h).unwrap();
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
    let states: Vec<_> = s.ownership_events.iter().map(|event| event.state).collect();
    assert_eq!(&states[..2], &[Ownership::Created, Ownership::Protected]);
    let (before, after) = if cause.is_some() {
        assert_eq!(s.allocation_failure, Some(AllocationFailure::Capacity));
        assert_eq!(states[2..], [Ownership::Aborted]);
        assert!(s.allocations.is_empty() && s.resource_events.is_empty() && a.handle.is_none());
        let r = s.rollback.unwrap();
        assert_eq!(r.destination, depth + 1);
        let slot = |v| match v {
            None => 0,
            Some(Value::Managed(h)) => id(h) + 1,
            _ => panic!("unexpected scalar"),
        };
        (slot(r.before), slot(r.after))
    } else {
        assert!(s.rollback.is_none() && s.allocation_failure.is_none());
        assert_eq!(states[2], Ownership::Committed(a.handle.unwrap()));
        (0, 0)
    };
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
    let reject = |trace: &[_]| assert!(prc_check(&m, trace, &out, layout, budget).is_err());
    let mut bad = t.clone();
    bad[i].ownership_events.remove(1);
    reject(&bad);
    let mut bad = t.clone();
    bad[i].safepoints[0].temporary.pop();
    reject(&bad);
    let mut bad = t.clone();
    bad[i].safepoints[0].survivors.retain(|h| *h != ids[0]);
    reject(&bad);
    let mut bad = t.clone();
    bad[i].allocation_attempts[0].after = Some(0);
    reject(&bad);
    if cause.is_some() {
        let mut bad = t.clone();
        bad[i].rollback = None;
        reject(&bad);
        let mut bad = t.clone();
        bad[i].rollback.as_mut().unwrap().after = Some(Value::Managed(ids[0]));
        reject(&bad);
    } else {
        let mut bad = t.clone();
        bad[i].rollback = Some(crate::resource_accounting::Rollback {
            destination: depth + 1,
            before: None,
            after: None,
        });
        reject(&bad);
    }
    let cause_id = match report.rejected {
        None => 0,
        Some(PressureCause::ObjectLimit) => 1,
        Some(PressureCause::ByteLimit) => 2,
        Some(PressureCause::Both) => 3,
    };
    let requests: Vec<_> = t[..=i]
        .iter()
        .flat_map(|step| {
            step.allocation_attempts
                .iter()
                .map(|attempt| (attempt.request.edge_capacity, attempt.request.payload_bytes))
        })
        .collect();
    assert_eq!(requests.len(), costs.len());
    println!(
        "PRESSURE {depth} {mode} {objects} {bytes} {} {} {} {} {} {cause_id} {before} {after} {} {} | {costs:?} | {roots:?} | {temp:?} | {edges:?} | {live:?} | {requests:?}",
        a.before,a.after_collection.unwrap(),a.after.unwrap(),a.handle.is_some(),s.rollback.is_some(),
        layout.object_bytes,layout.handle_bytes
    );
}

#[test]
fn pressure_replay() {
    failure_cost_controls();
    for depth in [1, 2, 4] {
        for garbage in [false, true] {
            temporary_only(depth, garbage);
        }
        for mode in 0..8 {
            observe(depth, mode);
        }
    }
    balance_cases();
}

// At the allocator boundary the scan supplies no frame roots. Only the
// pending payload protects the chain. A garbage object permits one retry.
fn temporary_only(depth: usize, garbage: bool) {
    let limit = depth + 1 + usize::from(garbage);
    let _guard = FrsLimits::set(limit, None);
    let mut heap = ManagedHeap::<false>::new();
    let mut roots = vec![];
    let mut nodes = vec![];
    for level in 0..=depth {
        let payload = if level == 0 {
            Payload::Text("leaf".into())
        } else {
            Payload::List(vec![nodes[level - 1]; 2])
        };
        nodes.push(
            heap.alloc(payload, &mut roots, |_| panic!("early pressure"), None)
                .unwrap(),
        );
    }
    let dead = garbage.then(|| {
        heap.alloc(
            Payload::Text("garbage".into()),
            &mut roots,
            |_| panic!("early pressure"),
            None,
        )
        .unwrap()
    });
    let mut events = vec![];
    let result = heap.alloc(
        Payload::List(vec![nodes[depth]; 2]),
        &mut roots,
        |frame_roots| assert!(frame_roots.is_empty()),
        Some(&mut events),
    );
    let [e] = events.as_slice() else {
        panic!("expected one collection")
    };
    assert!(e.pressure);
    assert_eq!(e.roots, e.temporary);
    assert_eq!(e.temporary, vec![handle(&nodes[depth]).unwrap(); 2]);
    for v in &nodes {
        assert!(heap.get(*v).is_ok());
    }
    if let Some(v) = dead {
        assert!(heap.get(v).is_err());
    }
    let attempt = heap.last_attempt.as_ref().unwrap();
    assert_eq!(heap.heap.live(), limit);
    assert_eq!(attempt.handle.is_some(), garbage);
    if garbage {
        let new = result.unwrap();
        assert!(heap.get(new).is_ok());
        assert_eq!(attempt.handle, handle(&new));
    } else {
        assert_eq!(result.unwrap_err().code, "RUN004");
        assert_eq!(attempt.after, attempt.after_collection);
        assert_eq!(heap.last_failure, Some(AllocationFailure::Capacity));
    }
    let id = |h| nodes.iter().position(|v| handle(v) == Some(h)).unwrap();
    let temporary: Vec<_> = e.temporary.iter().copied().map(id).collect();
    let mut edges = vec![];
    for (h, children) in &e.graph {
        for c in children {
            edges.push((id(*h), id(*c)));
        }
    }
    edges.sort_unstable();
    let mut live: Vec<_> = e.survivors.iter().copied().map(id).collect();
    live.sort_unstable();
    println!(
        "ISOLATED {depth} {garbage} {limit} {} | {temporary:?} | {edges:?} | {live:?}",
        attempt.handle.is_some()
    );
}

// Exercise failure recipes not covered by the list matrix. Keep the same
// MIR instruction and change only the two independent capacity limits.
fn failure_cost_controls() {
    use crate::p2_joint::failure;
    let base = accounting_layout().object_bytes;
    let run = |slots, instructions, objects, bytes, cause| {
        let m = Mir {
            slots,
            blocks: vec![Block {
                instructions,
                term: Some(Term::Return),
            }],
        };
        verify(&m).unwrap();
        let _guard = FrsLimits::set(objects, bytes);
        let (mut trace, mut out) = (vec![], vec![]);
        assert_eq!(
            run_exceptional_trace(&m, &mut out, &mut trace)
                .unwrap_err()
                .code,
            "RUN004"
        );
        failure::verify(&m, &trace, &out, cause);
        trace
    };
    let text = "çığ";
    let first = run(
        vec![Type::String],
        vec![Inst::Text(0, text.into())],
        1,
        Some(base + text.len() - 1),
        PressureCause::ByteLimit,
    );
    assert_eq!(first.len(), 1);
    for (objects, bytes, cause) in [
        (1, None, PressureCause::ObjectLimit),
        (2, Some(base + 1), PressureCause::ByteLimit),
        (1, Some(base + 1), PressureCause::Both),
    ] {
        run(
            vec![Type::String, Type::Optional(Box::new(Type::String))],
            vec![
                Inst::Text(0, "a".into()),
                Inst::Wrap(1, "Some".into(), Some(0)),
            ],
            objects,
            bytes,
            cause,
        );
    }
    let earlier = run(
        vec![Type::String, Type::String],
        vec![
            Inst::Text(0, "a".into()),
            Inst::Text(1, "b".into()),
            Inst::Text(0, text.into()),
            Inst::Print(1),
        ],
        1,
        None,
        PressureCause::ObjectLimit,
    );
    assert!(
        earlier[1].allocation_attempts[0].pressure
            && earlier[1].allocation_attempts[0].handle.is_some()
    );
    let rollback = earlier.last().unwrap().rollback.unwrap();
    assert_eq!((rollback.before, rollback.after), (None, None));
}

// Keep object 0 across all scans. Object 1 survives the first, then dies
// before the second. Allocations after its death must see the original totals.
fn balance_cases() {
    for phase in 0..3 {
        for reject in [false, true] {
            let text = |i| Inst::Text(i, format!("value{i}"));
            let mut ops: Vec<_> = (0..5).map(text).collect();
            ops.extend([Inst::Print(1), text(5)]);
            // Trigger the second sweep on pressure, before an allocation,
            // or one dispatch earlier on a non-allocating instruction.
            if phase != 0 {
                ops.resize(254 + phase, Inst::Const(9, Value::Int(0)));
            }
            ops.extend([text(6), text(7)]);
            let mut inputs = vec![0, 4, 6];
            if reject {
                inputs.push(7);
            }
            ops.push(Inst::List(8, inputs));
            let mut slots = vec![Type::String; 8];
            slots.extend([Type::List(Box::new(Type::String)), Type::Int]);
            let m = Mir {
                slots,
                blocks: vec![Block {
                    instructions: ops,
                    term: Some(Term::Return),
                }],
            };
            verify(&m).unwrap();
            let _guard = FrsLimits::set(4, None);
            let (mut t, mut out) = (vec![], vec![]);
            let result = run_exceptional_trace(&m, &mut out, &mut t);
            assert_eq!(out, b"value1\n");
            let ids: Vec<_> = t
                .iter()
                .flat_map(|s| &s.allocations)
                .map(|a| a.handle)
                .collect();
            let scans: Vec<_> = t.iter().flat_map(|s| &s.safepoints).collect();
            assert_eq!(scans.len(), 3);
            assert_eq!(
                [scans[0].pressure, scans[1].pressure, scans[2].pressure],
                [true, phase == 0, true]
            );
            for (scan, expected) in scans.iter().zip([
                vec![0, 1],
                vec![0, 4],
                if reject {
                    vec![0, 4, 6, 7]
                } else {
                    vec![0, 4, 6]
                },
            ]) {
                let mut live: Vec<_> = scan
                    .survivors
                    .iter()
                    .map(|h| ids.iter().position(|k| k == h).unwrap())
                    .collect();
                live.sort_unstable();
                assert_eq!(live, expected);
            }
            if phase > 0 {
                assert_eq!(t[255].allocation_attempts.len(), usize::from(phase == 1));
            }
            if reject {
                assert_eq!(result.unwrap_err().code, "RUN004");
                crate::p2_joint::failure::verify(&m, &t, &out, PressureCause::ObjectLimit);
            } else {
                result.unwrap();
                crate::p2_joint::verify(&m, &t, &out);
            }
            crate::p2_joint::gc_balance::offsets(&m, &t, &out, phase);
            println!("BALANCE_CASE {phase} {}", usize::from(reject));
        }
    }
}
