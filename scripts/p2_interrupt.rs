// Source-lowered mixed exits. Each frame registers a fallback before the
// return cleanup. Failure in that fallback is a second fault during unwind.
fn interrupted_program(n: usize, mask: usize, second: usize, primary: usize) -> Mir {
    let mut src = String::new();
    let fault = |code| {
        if code == 6 {
            "panic(\"stop\")"
        } else {
            "print(2/0)"
        }
    };
    for k in (0..n).rev() {
        let fallback = if second == k + 1 {
            format!(";{};print(98)", fault(8 - primary))
        } else {
            String::new()
        };
        let action = if k + 1 == n {
            format!("let a=[s,s];print(7);{};print(97)", fault(primary))
        } else {
            format!("f{}();print(96)", k + 1)
        };
        let exit = if mask & (1 << k) == 0 {
            "return Err(s)"
        } else {
            "let r:Result[String,String]=Err(s);let x=r?;print(99);return Ok(x)"
        };
        src.push_str(&format!("fn f{k}()->Result[String,String]{{let s=\"v{k}\";defer{{print({}){fallback}}};defer{{{action}}};{exit}}}\n",k+1));
    }
    src.push_str("fn main(){let c=\"caller\";defer{print(0)};f0();print(c)}");
    lower(src.as_bytes()).unwrap()
}

fn interrupt_case(n: usize, mask: usize, second: usize, primary: usize, dispatch: usize) {
    let mut m = interrupted_program(n, mask, second, primary);
    let mut base = vec![];
    run_exceptional_trace(&m, &mut vec![], &mut base).unwrap_err();
    let costs: Vec<_> = base
        .iter()
        .flat_map(|s| s.resource_events.iter().map(|r| r.charge))
        .collect();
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
    let _limits = FrsLimits::set(costs.len(), Some(costs.iter().sum()));
    let (mut t, mut out) = (vec![], vec![]);
    let err = run_exceptional_trace(&m, &mut out, &mut t).unwrap_err();
    let budget = 20_000_000;
    let i = dispatch - 1;
    let s = &t[i];
    use crate::exceptional_machine::PanicState;
    use crate::semantic_correspondence::{tac_check_history, Failure};
    let check = |trace: &[_], limit| tac_check_history(&m, trace, &out, limit);
    let used = budget - check(&t, budget).unwrap();
    assert_eq!(check(&t, used).unwrap(), 0);
    assert!(matches!(
        check(&t, used - 1),
        Err(Failure::BudgetExceeded(_))
    ));
    let mut token_budget = budget;
    crate::resource_accounting::audit_tokens(&m, &t, &mut token_budget).unwrap();
    let report = crate::resource_accounting::audit_runtime_attempts(&t, budget).unwrap();
    crate::p2_joint::verify(&m, &t, &out);
    assert_eq!(
        (report.committed, report.rejected, report.bytes),
        (costs.len(), 0, costs.iter().sum())
    );
    assert_eq!(s.sequence, i);
    let [sweep] = s.safepoints.as_slice() else {
        panic!("expected periodic GC")
    };
    assert!(!sweep.pressure);
    let Inst::List(dst, _) = m.blocks[s.block].instructions[s.instruction] else {
        panic!("expected list")
    };
    let [a] = s.allocation_attempts.as_slice() else {
        panic!("attempt count")
    };
    let h = a.handle.unwrap();
    assert!(!a.pressure && s.rollback.is_none());
    assert_eq!(a.after_collection, Some(a.before));
    assert_eq!(a.after, Some(report.bytes));
    assert!(t[i + 1].frame_handles[n].contains(&(dst, h)));
    assert_eq!(s.payload_values, t[i + 1].payload_values);
    let ids: Vec<_> = t[..i]
        .iter()
        .flat_map(|s| s.allocations.iter().map(|a| a.handle))
        .collect();
    let id = |h| ids.iter().position(|x| *x == h).unwrap();
    assert_eq!(ids.len() + 1, costs.len());
    let mut saved = vec![];
    for (k, &(frame, r, slot, x)) in s.payload_values.iter().enumerate() {
        let active = t[..=i]
            .iter()
            .rev()
            .find(|step| step.frame_ids.last() == Some(&frame))
            .unwrap();
        let [(_, reason)] = active.continuations.as_slice() else {
            panic!("missing continuation")
        };
        let (kind, v) = match reason {
            CleanupReason::Return(Some(v)) => (0, *v),
            CleanupReason::ResultPropagation(v) => (1, *v),
            _ => panic!("exit reason"),
        };
        assert_eq!(
            (frame, r, v, kind),
            (k + 1, 2 * (k + 1), slot, (mask >> k) & 1)
        );
        let obj = handle(&x).unwrap();
        assert!(sweep.roots.contains(&obj) && sweep.survivors.contains(&obj));
        saved.push((frame, r, id(obj), kind));
    }
    assert_eq!(saved.len(), n);
    let mut events = vec![];
    let mut snapshots = vec![];
    let mut faults = vec![];
    let mut remaining = n;
    for (j, step) in t[i..].iter().enumerate() {
        assert_eq!(step.payload_values, s.payload_values[..remaining]);
        if j > 0 {
            assert!(step.allocation_attempts.is_empty() && step.safepoints.is_empty());
        }
        if step.terminal.is_some() {
            continue;
        }
        if let Some(op) = m.blocks[step.block].instructions.get(step.instruction) {
            let code = match op {
                Inst::Panic(_) => 6,
                Inst::Binary(_, op, ..) | Inst::BinaryAt(_, op, ..) if op == "/" => 2,
                _ => 0,
            };
            if code != 0 {
                assert!(j > 0);
                assert_eq!(step.pending, !faults.is_empty());
                faults.push(code);
            }
        }
        for e in &step.lifecycle_events {
            let phase = match (e.event.to, e.event.reason) {
                (Lifecycle::Interrupted, None) => {
                    remaining -= 1;
                    assert_eq!(e.frame, remaining + 1);
                    1
                }
                (Lifecycle::Executing, Some(CleanupReason::Unwind)) => {
                    snapshots.push(
                        t[i + j + 1]
                            .payload_values
                            .iter()
                            .map(|p| id(handle(&p.3).unwrap()))
                            .collect::<Vec<_>>(),
                    );
                    2
                }
                (Lifecycle::Completed, Some(CleanupReason::Unwind)) => 3,
                (Lifecycle::Aborted, None) => {
                    remaining = 0;
                    4
                }
                _ => panic!("unexpected lifecycle"),
            };
            events.push((phase, e.frame, e.registration));
        }
    }
    let terminal = t.last().unwrap();
    assert!(terminal.payload_values.is_empty() && terminal.frame_handles.is_empty());
    let aborted = match terminal.terminal.unwrap() {
        PanicState::Unhandled => false,
        PanicState::Aborted => true,
        _ => panic!("normal exit"),
    };
    let transfers = t.iter().filter(|s| s.return_transfer.is_some()).count();
    assert_eq!(transfers, 0);
    let error = match err.code {
        "RUN006" => 6,
        "RUN002" => 2,
        _ => panic!("unexpected fault"),
    };
    let printed = std::str::from_utf8(&out)
        .unwrap()
        .lines()
        .map(|v| v.parse::<usize>().unwrap())
        .collect::<Vec<_>>();
    let first = t
        .iter()
        .position(|s| {
            s.lifecycle_events
                .iter()
                .any(|e| e.event.to == Lifecycle::Interrupted)
        })
        .unwrap();
    let reject = |bad: &[_]| assert!(check(bad, budget).is_err());
    let mut bad = t.clone();
    bad[first].return_transfer = Some((n, n - 1, dst, None, s.payload_values[n - 1].3));
    reject(&bad);
    let mut bad = t.clone();
    bad[first + 1].payload_values = s.payload_values.clone();
    reject(&bad);
    let mut bad = t.clone();
    bad[first].lifecycle_events[0].event.to = Lifecycle::Completed;
    reject(&bad);
    let mut bad = t.clone();
    bad[i + 1].payload_values.swap(0, n - 1);
    reject(&bad);
    let mut bad = t.clone();
    bad[i].rollback = Some(crate::resource_accounting::Rollback {
        destination: dst,
        before: None,
        after: None,
    });
    reject(&bad);
    if aborted {
        let mut bad = t.clone();
        bad.iter_mut()
            .rev()
            .find(|s| !s.lifecycle_events.is_empty())
            .unwrap()
            .lifecycle_events
            .pop();
        reject(&bad);
    }
    println!("INT {n} {mask} {second} {primary} {i} {} {} {error} {aborted} {transfers} | {costs:?} | {saved:?} | {events:?} | {snapshots:?} | {faults:?} | {printed:?}",a.before,report.bytes);
}
#[test]
fn interrupt_replay() {
    for (n, mask) in [(2, 1), (2, 2), (3, 2), (3, 5)] {
        for second in 0..=n {
            for primary in [2, 6] {
                for dispatch in [256, 512] {
                    interrupt_case(n, mask, second, primary, dispatch);
                }
            }
        }
    }
}
