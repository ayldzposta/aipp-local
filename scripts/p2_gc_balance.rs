//! Adversarial controls for single-request MIR steps. Run only on a trace
//! already accepted by the joint checker under the original heap limits.
use super::{check, failure, offsets::diagnose, CAP};
use crate::{
    exceptional_machine::TraceStep,
    mir::{accounting_layout, Mir},
    p2_cost::MISMATCH,
    resource_accounting::{audit_attempts, audit_tokens, AttemptReport, PressureCause},
    semantic_correspondence::Failure,
};

#[derive(Default)]
struct Coverage {
    retained: usize,
    periodic_drop: usize,
    pressure_drop: usize,
    survived_then_dropped: usize,
    decreased: usize,
    widened: usize,
    later_balances: usize,
}

fn propagate(
    tail: &mut [TraceStep],
    handle: crate::heap::Handle,
    shift: impl Fn(usize) -> usize,
    counts: &mut Coverage,
) -> bool {
    let mut live = true;
    let mut survived = false;
    for later in tail {
        // A periodic scan precedes 'before', even on a step with no
        // request. Pressure GC occurs between 'before' and 'after_collection'.
        let mut before = live;
        for gc in &later.safepoints {
            let kept = gc.survivors.contains(&handle);
            if live && !kept {
                counts.survived_then_dropped += usize::from(survived);
                if gc.pressure {
                    counts.pressure_drop += 1;
                } else {
                    counts.periodic_drop += 1;
                }
            }
            assert!(live || !kept, "collected handle returned");
            live = kept;
            survived |= live;
            if !gc.pressure {
                before = live;
            }
        }
        for next in &mut later.allocation_attempts {
            if before {
                next.before = shift(next.before);
                counts.later_balances += 1;
            }
            if live {
                next.after_collection = Some(shift(next.after_collection.unwrap()));
                next.after = Some(shift(next.after.unwrap()));
                counts.later_balances += 2;
            }
        }
    }
    counts.retained += usize::from(live);
    live
}

// Shift one charge in a possibly already edited trace. Apply the same
// transformation to every affected field, including a later edited step.
fn shift_charge(
    t: &mut [TraceStep],
    i: usize,
    delta: isize,
    edge: bool,
    counts: &mut Coverage,
) -> bool {
    let shift = |n: usize| n.checked_add_signed(delta).unwrap();
    let step = &mut t[i];
    let a = &mut step.allocation_attempts[0];
    if edge {
        assert_eq!(delta.unsigned_abs(), accounting_layout().handle_bytes);
        a.request.edge_capacity = a
            .request
            .edge_capacity
            .checked_add_signed(delta.signum())
            .unwrap();
        assert!(a.request.edge_capacity >= a.edges.len());
    } else {
        a.request.payload_bytes = shift(a.request.payload_bytes);
    }
    let handle = a.handle.unwrap();
    a.after = Some(shift(a.after.unwrap()));
    let event = &mut step.resource_events[0];
    event.payload_bytes = a.request.payload_bytes;
    event.edge_capacity = a.request.edge_capacity;
    event.charge = shift(event.charge);
    propagate(&mut t[i + 1..], handle, shift, counts)
}

/// Alter each committed request followed by a collection, one at a time.
/// No handles, reachability, ownership, limits or failed requests change.
pub(crate) fn verify(m: &Mir, t: &[TraceStep], out: &[u8], original: &AttemptReport) {
    let layout = accounting_layout();
    let mut counts = Coverage::default();
    let mut eligible = 0;
    if let Some(last) = t.iter().rposition(|s| !s.safepoints.is_empty()) {
        for i in 0..last {
            let Some(a) = t[i].allocation_attempts.first() else {
                continue;
            };
            assert_eq!(t[i].allocation_attempts.len(), 1);
            eligible += 1;
            // Keep exact fits and object-only failures below the byte ceiling.
            // For one-byte-short rejections, increasing preserves the shortfall.
            let decrease = a.request.payload_bytes > 0
                && (matches!(original.cause, None | Some(PressureCause::ObjectLimit))
                    || a.after == Some(layout.byte_limit));
            let widen = !decrease && a.request.edge_capacity > 0;
            let delta = if decrease {
                -1
            } else if widen {
                layout.handle_bytes as isize
            } else {
                1
            };
            counts.decreased += usize::from(decrease);
            counts.widened += usize::from(widen);
            let mut bad = t.to_vec();
            let live = shift_charge(&mut bad, i, delta, widen, &mut counts);
            // First establish that this is a consistent forgery. Recompute
            // all balances, graph closure, pressure flags and token events.
            let mut budget = CAP;
            let ledger = audit_attempts(&bad, layout, &mut budget).unwrap();
            audit_tokens(m, &bad, &mut budget).unwrap();
            let bytes = if live {
                original.bytes.checked_add_signed(delta).unwrap()
            } else {
                original.bytes
            };
            assert_eq!(ledger, AttemptReport { bytes, ..*original });
            let error = if original.rejected == 0 {
                check(m, &bad, out, CAP).unwrap_err()
            } else {
                failure::check(m, &bad, out, CAP).unwrap_err()
            };
            assert!(
                matches!(error, Failure::SemanticMismatch(d) if d.message == MISMATCH),
                "wrong rejection for allocation at step {i}"
            );
        }
    }
    let Coverage {
        retained,
        periodic_drop,
        pressure_drop,
        survived_then_dropped,
        decreased,
        widened,
        later_balances,
    } = counts;
    assert_eq!(eligible, retained + periodic_drop + pressure_drop);
    println!("\nGC_BALANCE {} {} {eligible} {retained} {periodic_drop} {pressure_drop} {survived_then_dropped} {decreased} {widened} {later_balances}",
             original.rejected, original.committed);
}

// The fixture knows which two objects it changed. The diagnostic receives
// only the MIR program and the altered trace. Cross-check its explanation
// against the real, unmodified heap observations and the signed delta.
pub(crate) fn offset_case(
    m: &Mir,
    t: &[TraceStep],
    out: &[u8],
    phase: usize,
    (first, second): (usize, usize),
    delta: isize,
    edge: bool,
) {
    let ids: Vec<_> = t.iter().filter(|s| !s.allocations.is_empty()).collect();
    let (i, j) = (ids[first].sequence, ids[second].sequence);
    let (a, b) = (
        ids[first].allocations[0].handle,
        ids[second].allocations[0].handle,
    );
    assert!(i < j && a != b && delta != 0);
    let mut bad = t.to_vec();
    let mut counts = Coverage::default();
    let final_a = shift_charge(&mut bad, i, delta, false, &mut counts);
    let final_b = shift_charge(&mut bad, j, -delta, edge, &mut counts);
    assert_eq!(
        bad[j].allocation_attempts[0].after,
        t[j].allocation_attempts[0].after
    );
    let layout = accounting_layout();
    let true_report = crate::resource_accounting::audit_runtime_attempts(t, CAP).unwrap();
    let mut budget = CAP;
    let ledger = audit_attempts(&bad, layout, &mut budget).unwrap();
    audit_tokens(m, &bad, &mut budget).unwrap();
    let diff = delta * (final_a as isize - final_b as isize);
    let bytes = true_report.bytes.checked_add_signed(diff).unwrap();
    assert_eq!(
        ledger,
        AttemptReport {
            bytes,
            ..true_report
        }
    );

    let err = if ledger.rejected == 0 {
        check(m, &bad, out, CAP).unwrap_err()
    } else {
        failure::check(m, &bad, out, CAP).unwrap_err()
    };
    assert!(matches!(err, Failure::SemanticMismatch(d) if d.message == MISMATCH));

    let diagnosis = diagnose(m, &bad, CAP).unwrap().unwrap();
    let pair = if delta > 0 {
        (first, second)
    } else {
        (second, first)
    };
    assert_eq!((diagnosis.inflated, diagnosis.reduced), pair);
    assert_eq!(diagnosis.bytes, delta.unsigned_abs());
    let split = t[j + 1..].iter().find_map(|s| {
        s.safepoints.iter().find_map(|gc| {
            let x = gc.survivors.contains(&a);
            let y = gc.survivors.contains(&b);
            if x == y {
                return None;
            }
            let expected_bytes: usize = ids
                .iter()
                .filter(|obj| gc.survivors.contains(&obj.allocations[0].handle))
                .map(|obj| obj.resource_events[0].charge)
                .sum();
            Some(super::offsets::Split {
                sequence: s.sequence,
                pressure: gc.pressure,
                survivor: if x { first } else { second },
                expected_bytes,
                recorded_bytes: expected_bytes
                    .checked_add_signed(if x { delta } else { -delta })
                    .unwrap(),
            })
        })
    });
    assert_eq!(diagnosis.first_split, split);
    let detail = match split {
        None => "none".to_string(),
        Some(s) => format!(
            "{} {} {} {} {}",
            s.sequence,
            usize::from(s.pressure),
            s.survivor,
            s.expected_bytes,
            s.recorded_bytes
        ),
    };
    println!(
        "OFFSET {phase} {} {first} {second} {delta} {diff} {detail}",
        ledger.rejected
    );
}

pub(crate) fn offsets(m: &Mir, t: &[TraceStep], out: &[u8], phase: usize) {
    assert_eq!(diagnose(m, t, CAP).unwrap(), None);
    assert!(matches!(diagnose(m, t, 0), Err(Failure::BudgetExceeded(_))));
    for pair in [
        (0, 1),
        (0, 2),
        (1, 3),
        (2, 3),
        (0, 4),
        (0, 5),
        (1, 4),
        (4, 7),
    ] {
        for delta in [-6, -1, 1, 6] {
            offset_case(m, t, out, phase, pair, delta, false);
        }
    }
    // No false pairs from single, unequal, three-way or non-overlapping edits.
    for edits in [
        &[(0, 1)][..],
        &[(0, 2), (1, -1)],
        &[(0, 2), (1, -1), (2, -1)],
        &[(2, 1), (4, -1)],
    ] {
        let mut bad = t.to_vec();
        for &(i, delta) in edits {
            shift_charge(&mut bad, i, delta, false, &mut Coverage::default());
        }
        assert_eq!(diagnose(m, &bad, CAP).unwrap(), None);
    }

    // Even a balanced pair cannot excuse a missing sweep or a stale balance.
    let mut bad = t.to_vec();
    shift_charge(&mut bad, 0, 1, false, &mut Coverage::default());
    shift_charge(&mut bad, 1, -1, false, &mut Coverage::default());
    bad[4].allocation_attempts[0].after_collection = None;
    assert!(matches!(
        diagnose(m, &bad, CAP),
        Err(Failure::SemanticMismatch(_))
    ));
    bad[4] = t[4].clone();
    bad[4].safepoints.clear();
    assert!(matches!(
        diagnose(m, &bad, CAP),
        Err(Failure::SemanticMismatch(_))
    ));
}
