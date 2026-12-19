//! Adversarial controls for single-request MIR steps. Run only on a trace
//! already accepted by the joint checker under the original heap limits.
use super::{check, failure, CAP};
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
            let handle = a.handle.unwrap();
            eligible += 1;
            // Keep exact fits and object-only failures below the byte ceiling.
            // For one-byte-short rejections, increasing preserves the shortfall.
            let decrease = a.request.payload_bytes > 0
                && (matches!(original.cause, None | Some(PressureCause::ObjectLimit))
                    || a.after == Some(layout.byte_limit));
            let widen = !decrease && a.request.edge_capacity > 0;
            let shift = |n: usize| {
                if decrease {
                    n.checked_sub(1)
                } else {
                    n.checked_add(if widen { layout.handle_bytes } else { 1 })
                }
                .unwrap()
            };
            counts.decreased += usize::from(decrease);
            counts.widened += usize::from(widen);
            let mut bad = t.to_vec();
            let step = &mut bad[i];
            let changed = &mut step.allocation_attempts[0];
            if widen {
                changed.request.edge_capacity += 1;
            } else {
                changed.request.payload_bytes = shift(a.request.payload_bytes);
            }
            changed.after = Some(shift(a.after.unwrap()));
            let event = &mut step.resource_events[0];
            event.payload_bytes = changed.request.payload_bytes;
            event.edge_capacity = changed.request.edge_capacity;
            event.charge = shift(event.charge);

            let live = propagate(&mut bad[i + 1..], handle, shift, &mut counts);
            // First establish that this is a consistent forgery. Recompute
            // all balances, graph closure, pressure flags and token events.
            let mut budget = CAP;
            let ledger = audit_attempts(&bad, layout, &mut budget).unwrap();
            audit_tokens(m, &bad, &mut budget).unwrap();
            let bytes = if live {
                shift(original.bytes)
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
