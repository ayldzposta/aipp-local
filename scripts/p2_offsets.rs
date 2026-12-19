//! Verification-only explanation of two compensating charge edits. This is
//! a diagnostic, never an acceptance path. Use the joint checker for that.
use super::{mismatch, replay_history, Failure};
use crate::{
    exceptional_machine::TraceStep,
    mir::{accounting_layout, Mir},
    p2_cost::{recipe, spend},
    resource_accounting::{audit_attempts, audit_tokens},
};
use std::collections::HashSet;

#[derive(Debug, PartialEq, Eq)]
pub struct Split {
    pub sequence: usize,
    pub pressure: bool,
    pub survivor: usize,
    pub expected_bytes: usize,
    pub recorded_bytes: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Offset {
    pub inflated: usize,
    pub reduced: usize,
    pub bytes: usize,
    pub first_split: Option<Split>,
}

/// Identify a single balanced pair by allocation ordinal, without a clean
/// reference trace. None means no such pair, not that the trace is valid.
/// Both objects must coexist at the second commit. A sweep in that dispatch
/// precedes the commit and cannot yet reveal a split.
pub fn diagnose(m: &Mir, t: &[TraceStep], limit: usize) -> Result<Option<Offset>, Failure> {
    let layout = accounting_layout();
    let mut budget = limit.min(20_000_000);
    let (mut history, mut execution) = (vec![], None);
    let cut = replay_history(
        m,
        layout,
        &mut budget,
        true,
        true,
        &mut history,
        &mut execution,
    )?;
    let execution = execution.ok_or_else(mismatch)?;
    let report = audit_attempts(t, layout, &mut budget)?;
    if execution.steps.len() + usize::from(cut.is_none()) != t.len()
        || report.cause != cut.as_ref().map(|p| p.cause)
        || t.last().and_then(|s| s.terminal) != cut.is_none().then_some(execution.terminal)
    {
        return Err(mismatch().into());
    }
    audit_tokens(m, t, &mut budget)?;
    let mut handles = vec![];
    let mut costs = vec![];
    let mut edits = vec![];
    let mut events = history.iter();
    for (i, (step, obj)) in execution
        .steps
        .iter()
        .zip(&execution.allocations)
        .enumerate()
    {
        let s = &t[i];
        spend(&mut budget, 1 + s.safepoints.len())?;
        if (s.block, s.instruction) != (step.block, step.instruction) {
            return Err(mismatch().into());
        }
        for gc in &s.safepoints {
            let e = events.next().ok_or_else(mismatch)?;
            spend(&mut budget, e.survivors.len() + gc.survivors.len())?;
            let actual: HashSet<_> = gc.survivors.iter().copied().collect();
            if (i, gc.pressure) != (e.sequence, e.pressure)
                || actual.len() != e.survivors.len()
                || !e
                    .survivors
                    .iter()
                    .all(|&id| handles.get(id).is_some_and(|h| actual.contains(h)))
            {
                return Err(mismatch().into());
            }
        }
        if let Some(p) = cut.as_ref().filter(|p| p.sequence == i) {
            let [a] = s.allocation_attempts.as_slice() else {
                return Err(mismatch().into());
            };
            if a.handle.is_some() || a.request != p.request || p.committed != handles.len() {
                return Err(mismatch().into());
            }
            continue;
        }
        let Some(obj) = obj else {
            if !s.allocation_attempts.is_empty() {
                return Err(mismatch().into());
            }
            continue;
        };
        let ([allocation], [event]) = (s.allocations.as_slice(), s.resource_events.as_slice())
        else {
            return Err(mismatch().into());
        };
        if obj.id != handles.len() {
            return Err(mismatch().into());
        }
        handles.push(allocation.handle);
        let inst = &m.blocks[step.block].instructions[step.instruction];
        let expected = recipe(inst, &obj.edges, &mut budget)?;
        costs.push((expected.charge, event.charge));
        if expected != *event {
            edits.push((i, obj.id, event.charge as i128 - expected.charge as i128));
        }
    }
    if events.next().is_some() || report.committed != costs.len() {
        return Err(mismatch().into());
    }
    let &[(first, a, x), (second, b, y)] = edits.as_slice() else {
        return Ok(None);
    };
    if x == 0 || x != -y {
        return Ok(None);
    }
    let (inflated, reduced) = if x > 0 { (a, b) } else { (b, a) };
    let mut offset = Offset {
        inflated,
        reduced,
        bytes: x.unsigned_abs() as usize,
        first_split: None,
    };
    for e in history.into_iter().filter(|e| e.sequence > first) {
        spend(&mut budget, 1 + e.survivors.len())?;
        let live_a = e.survivors.contains(&a);
        if e.sequence <= second {
            if !live_a {
                return Ok(None);
            }
            continue;
        }
        let live_b = e.survivors.contains(&b);
        if live_a == live_b {
            continue;
        }
        // Use MIR reachability, including indirect children, once per ordinal.
        let (mut expected_bytes, mut recorded_bytes) = (0usize, 0usize);
        for id in e.survivors {
            let &(real, claimed) = costs.get(id).ok_or_else(mismatch)?;
            expected_bytes = expected_bytes.checked_add(real).ok_or_else(mismatch)?;
            recorded_bytes = recorded_bytes.checked_add(claimed).ok_or_else(mismatch)?;
        }
        offset.first_split = Some(Split {
            sequence: e.sequence,
            pressure: e.pressure,
            survivor: if live_a { a } else { b },
            expected_bytes,
            recorded_bytes,
        });
        break;
    }
    Ok(Some(offset))
}
