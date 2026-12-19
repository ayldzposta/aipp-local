//! Reconstruct costs through the first failed request. The MIR predictor
//! chooses the cut and GC schedule before the trace is inspected.
#[cfg(test)]
use super::MISMATCH;
use super::{mismatch, recipe, spend};
use crate::{
    exceptional_machine::TraceStep,
    independent_exceptional::{self as oracle, Prior},
    independent_liveness,
    mir::{self, accounting_layout, Inst, Mir, Value},
    resource_accounting::{AllocationFailure, PredictionLedger, PressureCause, Request, Rollback},
    semantic_correspondence::{self as sc, Failure},
    Diagnostic,
};

#[derive(Debug)]
pub struct Rejection {
    pub committed: usize,
    pub before: usize,
    pub kept: usize,
    pub cost: usize,
    pub cause: PressureCause,
    pub remaining: usize,
}

fn reconstruct(m: &Mir, trace: &[TraceStep], limit: usize) -> Result<Rejection, Failure> {
    let layout = accounting_layout();
    let (cut, history, mut budget) = sc::predict_collection_history(m, layout, limit)?;
    let cut = cut.ok_or_else(mismatch)?;
    if trace.len() != cut.sequence + 1 {
        return Err(mismatch().into());
    }

    // Snapshot the prior after periodic pruning but before the rejecting
    // pressure scan. Earlier pressure collections must still prune stale slots.
    let maps = independent_liveness::solve(m, &mut budget)?;
    let maps = &maps;
    let mut scans = history.iter().peekable();
    let execution = oracle::run_historical_prefix(
        m,
        &mut budget,
        cut.sequence,
        &mut |i, step, snapshot, _, prune, suspend, b| {
            spend(b, 1 + snapshot.len())?;
            let mut collect = false;
            while scans.peek().is_some_and(|e| e.sequence == i) {
                let event = scans.next().ok_or_else(mismatch)?;
                collect |= i != cut.sequence || !event.pressure;
            }
            if !step.pending && step.continuations.is_empty() {
                let dead = |ip: usize| {
                    snapshot.iter().filter_map(move |&(frame, slot, _)| {
                        (frame + 1 == step.depth
                            && maps[step.block][ip].binary_search(&slot).is_err())
                        .then_some(slot)
                    })
                };
                if collect {
                    prune.extend(dead(step.instruction));
                }
                if matches!(
                    m.blocks[step.block].instructions.get(step.instruction),
                    Some(Inst::Invoke(..))
                ) {
                    suspend.extend(dead(step.instruction + 1));
                }
            }
            Ok(false)
        },
    )?;
    if execution.steps.len() != trace.len() || scans.next().is_some() {
        return Err(mismatch().into());
    }
    let mut events = history.iter().peekable();
    let mut ledger = PredictionLedger::new(layout);
    let mut handles = Vec::new();
    for (i, ((step, obj), s)) in execution
        .steps
        .iter()
        .zip(&execution.allocations)
        .zip(trace)
        .enumerate()
    {
        spend(&mut budget, 1 + s.safepoints.len())?;
        if (s.sequence, s.block, s.instruction) != (i, step.block, step.instruction)
            || s.terminal.is_some()
        {
            return Err(mismatch().into());
        }
        let mut observed = s.safepoints.iter();
        let mut sweep = |pressure: bool,
                         ledger: &mut PredictionLedger,
                         b: &mut usize|
         -> Result<bool, Diagnostic> {
            if !events
                .peek()
                .is_some_and(|e| e.sequence == i && e.pressure == pressure)
            {
                return Ok(false);
            }
            let event = events.next().ok_or_else(mismatch)?;
            let gc = observed.next().ok_or_else(mismatch)?;
            spend(b, 1 + handles.len() + event.survivors.len())?;
            if gc.pressure != pressure || gc.survivors.len() != event.survivors.len() {
                return Err(mismatch());
            }
            ledger.collect(&event.survivors)?;
            Ok(true)
        };
        sweep(false, &mut ledger, &mut budget)?;
        let Some(obj) = obj else {
            if observed.next().is_some()
                || !s.allocation_attempts.is_empty()
                || !s.resource_events.is_empty()
                || s.rollback.is_some()
            {
                return Err(mismatch().into());
            }
            continue;
        };
        let inst = &m.blocks[step.block].instructions[step.instruction];
        let expected = recipe(inst, &obj.edges, &mut budget)?;
        let request = Request {
            payload_bytes: expected.payload_bytes,
            edge_capacity: expected.edge_capacity,
        };
        let [a] = s.allocation_attempts.as_slice() else {
            return Err(mismatch().into());
        };
        let before = ledger.bytes();
        let pressure = ledger.pressure(request)?;
        if obj.id != handles.len()
            || a.request != request
            || a.before != before
            || a.pressure != pressure
            || sweep(true, &mut ledger, &mut budget)? != pressure
            || observed.next().is_some()
        {
            return Err(mismatch().into());
        }
        let kept = ledger.bytes();
        if a.after_collection != Some(kept) {
            return Err(mismatch().into());
        }
        if i != cut.sequence {
            ledger.allocate(obj.id, request)?;
            if s.resource_events.as_slice() != [expected]
                || a.after != Some(ledger.bytes())
                || s.rollback.is_some()
            {
                return Err(mismatch().into());
            }
            handles.push(a.handle.ok_or_else(mismatch)?);
            continue;
        }
        let cause = ledger.pressure_cause(request)?.ok_or_else(mismatch)?;
        if !pressure
            || cause != cut.cause
            || cut.bytes != kept
            || cut.request != request
            || cut.committed != handles.len()
            || events.next().is_some()
            || a.handle.is_some()
            || a.after != Some(kept)
            || !s.allocations.is_empty()
            || !s.resource_events.is_empty()
            || s.resource_failure != Some("RUN004")
            || s.allocation_failure != Some(AllocationFailure::Capacity)
        {
            return Err(mismatch().into());
        }
        let destination = mir::operands(inst).1.ok_or_else(mismatch)?;
        let prior = match execution.prior.ok_or_else(mismatch)? {
            Prior::Empty => None,
            Prior::Int(x) => Some(Value::Int(x)),
            Prior::Bool(x) => Some(Value::Bool(x)),
            Prior::Object(id) => Some(Value::Managed(*handles.get(id).ok_or_else(mismatch)?)),
        };
        let pruned = matches!(prior, Some(Value::Managed(_)))
            && !step.pending
            && step.continuations.is_empty()
            && maps[step.block][step.instruction]
                .binary_search(&destination)
                .is_err();
        let after = if pruned { None } else { prior };
        if s.rollback
            != Some(Rollback {
                destination,
                before: prior,
                after,
            })
        {
            return Err(mismatch().into());
        }
        return Ok(Rejection {
            committed: handles.len(),
            before,
            kept,
            cost: expected.charge,
            cause,
            remaining: budget,
        });
    }
    Err(mismatch().into())
}

// audit_projection returns on its first matching final candidate. Charge
// the unvisited candidate headers too, so hash iteration order cannot
// change the joint verifier's budget at a branching failure boundary.
thread_local! {
    static TAIL: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

pub(crate) fn observe_tail(mut depths: impl Iterator<Item = usize>) {
    let skipped = depths.try_fold(0usize, |n, depth| n.checked_add(1)?.checked_add(depth));
    TAIL.with(|v| v.set(skipped));
}

/// PRC authenticates the concrete handles, roots, ownership, control flow
/// and output against the same program under the remaining budget.
pub fn check(m: &Mir, t: &[TraceStep], out: &[u8], limit: usize) -> Result<Rejection, Failure> {
    let mut r = reconstruct(m, t, limit)?;
    TAIL.with(|v| v.set(None));
    let prc = sc::prc_check(m, t, out, accounting_layout(), r.remaining)?;
    if prc.rejected != Some(r.cause) {
        return Err(mismatch().into());
    }
    r.remaining = prc.remaining_budget;
    let skipped = TAIL.with(|v| v.take()).ok_or_else(mismatch)?;
    spend(&mut r.remaining, skipped)?;
    Ok(r)
}

#[cfg(test)]
pub fn verify(m: &Mir, t: &[TraceStep], out: &[u8], cause: PressureCause) {
    let cap = 20_000_000;
    let r = check(m, t, out, cap).unwrap();
    assert_eq!(r.cause, cause);
    crate::p2_joint::gc_balance::verify(
        m,
        t,
        out,
        &crate::resource_accounting::AttemptReport {
            committed: r.committed,
            rejected: 1,
            bytes: r.kept,
            cause: Some(r.cause),
        },
    );
    let used = cap - r.remaining;
    if t.len() < 128 {
        assert_eq!(check(m, t, out, used).unwrap().remaining, 0);
        assert!(matches!(
            check(m, t, out, used - 1),
            Err(Failure::BudgetExceeded(_))
        ));
    }
    let last = t.len() - 1;
    let mut forged = t.to_vec();
    for mutation in 0..8 {
        let s = &mut forged[last];
        let a = &mut s.allocation_attempts[0];
        match mutation {
            0 => a.request.payload_bytes += 1,
            1 => a.request.edge_capacity += 1,
            2 => a.after = Some(r.kept + r.cost),
            3 => {
                a.after_collection = Some(r.kept + 1);
                a.after = Some(r.kept + 1);
            }
            4 => s.rollback.as_mut().unwrap().destination ^= 1,
            5 => {
                s.safepoints.pop();
            }
            6 => a.before ^= 1,
            _ => {
                let rollback = s.rollback.as_mut().unwrap();
                rollback.before = Some(Value::Int(123));
                rollback.after = rollback.before;
            }
        }
        if mutation == 0 {
            // An inflated rejected request changes no committed bytes and
            // still exceeds capacity. A byte ledger alone cannot detect it.
            let ledger = crate::resource_accounting::audit_runtime_attempts(&forged, cap).unwrap();
            assert_eq!((ledger.rejected, ledger.bytes), (1, r.kept));
        }
        assert!(
            matches!(check(m,&forged,out,cap),Err(Failure::SemanticMismatch(d)) if d.message==MISMATCH),
            "mutation {mutation}"
        );
        forged[last] = t[last].clone();
    }
    if let Some(i) = t[..last].iter().rposition(|s| !s.allocations.is_empty()) {
        let a = &mut forged[i].allocation_attempts[0];
        a.request.payload_bytes += 1;
        *a.after.as_mut().unwrap() += 1;
        let event = &mut forged[i].resource_events[0];
        event.payload_bytes += 1;
        event.charge += 1;
        assert!(
            matches!(check(m,&forged,out,cap),Err(Failure::SemanticMismatch(d)) if d.message==MISMATCH)
        );
    }
    println!(
        "\nREJECT_COST {} {} {} {} {} {:?} {} {} {}",
        t.len(),
        r.committed,
        r.before,
        r.kept,
        r.cost,
        r.cause,
        used,
        t.iter()
            .flat_map(|s| &s.safepoints)
            .filter(|e| !e.pressure)
            .count(),
        t.iter()
            .flat_map(|s| &s.safepoints)
            .filter(|e| e.pressure)
            .count()
    );
}
