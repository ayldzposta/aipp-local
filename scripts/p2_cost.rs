//! Reconstruct host allocation charges from a separate execution of MIR.
//! Input to the recipe excludes the recorded request, resource events and handles.
use crate::{
    exceptional_machine::TraceStep,
    heap::Handle,
    independent_exceptional as oracle,
    mir::{accounting_layout, Inst, Mir, Value},
    resource_accounting::{Observation, Request},
    Diagnostic,
};
use std::mem::{size_of, MaybeUninit};

#[path = "p2_failure_cost.rs"]
pub mod failure;

pub const MISMATCH: &str = "allocation disagrees with independent MIR cost";

fn mismatch() -> Diagnostic {
    Diagnostic {
        code: "MIR002",
        start: 0,
        end: 0,
        message: MISMATCH,
    }
}

pub(crate) fn spend(b: &mut usize, n: usize) -> Result<(), Diagnostic> {
    *b = b.checked_sub(n).ok_or(Diagnostic {
        code: "SRA001",
        start: 0,
        end: 0,
        message: "MIR cost budget exhausted",
    })?;
    Ok(())
}

// Reproduce the pinned Rust collection strategies, including inline singleton
// lists. Only the layout of a handle matters. No handle is fabricated or read.
pub(crate) fn recipe(
    inst: &Inst,
    edges: &[usize],
    b: &mut usize,
) -> Result<Observation, Diagnostic> {
    let marker = |_: &usize| MaybeUninit::<Handle>::uninit();
    let (payload_bytes, edge_capacity) = match inst {
        Inst::Text(_, text) if edges.is_empty() => {
            spend(b, text.len())?;
            (text.clone().capacity(), 0)
        }
        Inst::Wrap(_, tag, arg) if edges.len() <= usize::from(arg.is_some()) => {
            spend(b, tag.len())?;
            let capacity = arg
                .iter()
                .filter_map(|_| edges.first().map(marker))
                .collect::<Vec<_>>()
                .capacity();
            (tag.clone().capacity(), capacity)
        }
        Inst::List(_, args) if edges.len() <= args.len() => {
            spend(b, args.len())?;
            if args.len() == 1 {
                (
                    0,
                    edges
                        .first()
                        .map(marker)
                        .into_iter()
                        .collect::<Vec<_>>()
                        .capacity(),
                )
            } else {
                let slots = args
                    .iter()
                    .map(|_| Ok(Value::Int(0)))
                    .collect::<Result<Vec<_>, Diagnostic>>()?
                    .capacity();
                // The independent oracle retains managed operands in order,
                // including aliases. Scalar elements consume no edge capacity.
                let capacity = (0..args.len())
                    .filter_map(|i| edges.get(i).map(marker))
                    .collect::<Vec<_>>()
                    .capacity();
                (
                    slots.checked_mul(size_of::<Value>()).ok_or_else(mismatch)?,
                    capacity,
                )
            }
        }
        _ => return Err(mismatch()),
    };
    let layout = accounting_layout();
    let charge = edge_capacity
        .checked_mul(layout.handle_bytes)
        .and_then(|x| x.checked_add(layout.object_bytes))
        .and_then(|x| x.checked_add(payload_bytes))
        .ok_or_else(mismatch)?;
    Ok(Observation {
        payload_bytes,
        edge_capacity,
        charge,
    })
}

pub fn audit(m: &Mir, t: &[TraceStep], b: &mut usize) -> Result<(), Diagnostic> {
    let execution = oracle::run_budget(m, b)?;
    if execution.steps.len() + 1 != t.len() || execution.allocations.len() != execution.steps.len()
    {
        return Err(mismatch());
    }
    for ((step, obj), actual) in execution.steps.iter().zip(&execution.allocations).zip(t) {
        spend(b, 1)?;
        if (step.block, step.instruction) != (actual.block, actual.instruction) {
            return Err(mismatch());
        }
        let Some(obj) = obj else {
            if !actual.allocation_attempts.is_empty() || !actual.resource_events.is_empty() {
                return Err(mismatch());
            }
            continue;
        };
        let inst = m
            .blocks
            .get(step.block)
            .and_then(|block| block.instructions.get(step.instruction))
            .ok_or_else(mismatch)?;
        let expected = recipe(inst, &obj.edges, b)?;
        let request = Request {
            payload_bytes: expected.payload_bytes,
            edge_capacity: expected.edge_capacity,
        };
        let [attempt] = actual.allocation_attempts.as_slice() else {
            return Err(mismatch());
        };
        if attempt.request != request || actual.resource_events.as_slice() != [expected] {
            return Err(mismatch());
        }
    }
    Ok(())
}

// A short trace without collection permits coordinated changes at every
// allocation, including earlier requests whose charge feeds later attempts.
#[test]
fn coordinated() {
    use crate::{
        mir::{self, Block, Term},
        resource_accounting::{audit_attempts, audit_tokens},
        semantic::Type,
        semantic_correspondence::{tac_check_history, Failure},
    };
    let mut m = Mir::default();
    let mut ops = Vec::new();
    let mut text = String::with_capacity(256);
    text.push_str("çığ");
    m.slots.push(Type::String);
    ops.push(Inst::Text(0, text));
    m.slots.push(Type::Int);
    ops.push(Inst::Const(1, Value::Int(7)));
    for (slot, ty) in [(0, Type::String), (1, Type::Int)] {
        for n in [0, 1, 2, 3, 4, 5, 8, 9] {
            ops.push(Inst::List(m.slots.len(), vec![slot; n]));
            m.slots.push(Type::List(Box::new(ty.clone())));
        }
        ops.push(Inst::Wrap(m.slots.len(), "Some".into(), Some(slot)));
        m.slots.push(Type::Optional(Box::new(ty)));
    }
    m.blocks.push(Block {
        instructions: ops,
        term: Some(Term::Return),
    });
    mir::verify(&m).unwrap();
    let (mut t, mut out) = (vec![], vec![]);
    mir::run_exceptional_trace(&m, &mut out, &mut t).unwrap();
    let cap = 20_000_000;
    let check = |trace: &[_], limit| crate::p2_joint::check(&m, trace, &out, limit);
    let report = check(&t, cap).unwrap();
    let used = cap - report.remaining;
    assert_eq!(check(&t, used).unwrap().remaining, 0);
    assert!(matches!(
        check(&t, used - 1),
        Err(Failure::BudgetExceeded(_))
    ));
    let layout = accounting_layout();
    let mut counts = [0; 3];
    for (i, step) in t.iter().enumerate() {
        let Some(original) = step.allocation_attempts.first() else {
            continue;
        };
        for kind in 0..3 {
            let mut bad = t.clone();
            let a = &mut bad[i].allocation_attempts[0];
            let delta = match kind {
                0 => {
                    a.request.payload_bytes += 1;
                    1
                }
                1 => {
                    a.request.edge_capacity += 1;
                    layout.handle_bytes
                }
                _ if original.request.edge_capacity > original.edges.len() => {
                    a.request.edge_capacity -= 1;
                    a.request.payload_bytes += layout.handle_bytes;
                    0
                }
                _ => continue,
            };
            let request = a.request;
            *a.after.as_mut().unwrap() += delta;
            let observation = &mut bad[i].resource_events[0];
            observation.payload_bytes = request.payload_bytes;
            observation.edge_capacity = request.edge_capacity;
            observation.charge += delta;
            for later in &mut bad[i + 1..] {
                for next in &mut later.allocation_attempts {
                    next.before += delta;
                    *next.after_collection.as_mut().unwrap() += delta;
                    *next.after.as_mut().unwrap() += delta;
                }
            }
            // Require all three previous checks to accept the forged history.
            let mut left = cap;
            assert_eq!(
                audit_attempts(&bad, layout, &mut left).unwrap().bytes,
                report.attempts.bytes + delta
            );
            audit_tokens(&m, &bad, &mut left).unwrap();
            tac_check_history(&m, &bad, &out, left).unwrap();
            assert!(
                matches!(check(&bad,cap),Err(Failure::SemanticMismatch(d)) if d.message==MISMATCH)
            );
            counts[kind] += 1;
        }
    }
    assert_eq!(counts[..2], [19, 19]);
    assert!(counts[2] > 0);
    println!(
        "COST payload={} edges={} unchanged_total={}",
        counts[0], counts[1], counts[2]
    );
}
