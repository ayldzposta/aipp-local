//! Verification-only composition for completed histories and capacity failures.
//! Use failure::check for rejected allocations and check for completed histories.
//! A panic or double fault after committed allocations is in scope.
pub use crate::p2_cost::failure;
pub use crate::semantic_correspondence::offsets;
use crate::{
    exceptional_machine::TraceStep,
    mir::{accounting_layout, Mir},
    resource_accounting::{audit_attempts, audit_tokens, AttemptReport, Ownership},
    semantic_correspondence::{tac_check_history, Failure},
};

#[cfg(test)]
#[path = "p2_gc_balance.rs"]
pub(crate) mod gc_balance;

const CAP: usize = 20_000_000;

#[derive(Debug)]
pub struct Report {
    pub attempts: AttemptReport,
    pub remaining: usize,
}

/// Each layer consumes the previous layer's remainder. No successful prefix
/// can substitute for a complete TAC history or mask a later rejection.
pub fn check(m: &Mir, t: &[TraceStep], out: &[u8], limit: usize) -> Result<Report, Failure> {
    let mut remaining = limit.min(CAP);
    crate::p2_cost::audit(m, t, &mut remaining)?;
    let attempts = audit_attempts(t, accounting_layout(), &mut remaining)?;
    audit_tokens(m, t, &mut remaining)?;
    remaining = tac_check_history(m, t, out, remaining)?;
    Ok(Report {
        attempts,
        remaining,
    })
}

/// Run on the original execution while its thread-local limits still apply.
pub fn verify(m: &Mir, t: &[TraceStep], out: &[u8]) -> Report {
    let report = check(m, t, out, CAP).unwrap();
    let used = CAP - report.remaining;
    assert_eq!(report.attempts.rejected, 0);
    assert_eq!(
        report.attempts.committed,
        t.iter().map(|s| s.allocations.len()).sum::<usize>()
    );
    #[cfg(test)]
    gc_balance::verify(m, t, out, &report.attempts);
    let Some(i) = t.iter().rposition(|s| !s.allocation_attempts.is_empty()) else {
        assert_eq!(report.attempts.committed, 0);
        println!("\nSCALAR {}", t.len());
        return report;
    };
    // Check exact exhaustion on small histories, including successful retries.
    if t.len() < 128 {
        assert_eq!(check(m, t, out, used).unwrap().remaining, 0);
        assert!(matches!(
            check(m, t, out, used - 1),
            Err(Failure::BudgetExceeded(_))
        ));
    }
    let mut forged = t.to_vec();
    for mutation in 0..6 {
        let step = &mut forged[i];
        let a = step.allocation_attempts.last_mut().unwrap();
        match mutation {
            0 => a.after = Some(a.after.unwrap() ^ 1),
            1 => a.after_collection = None,
            2 => step.resource_events.last_mut().unwrap().charge ^= 1,
            3 => step.ownership_events.last_mut().unwrap().state = Ownership::Aborted,
            4 => step.ownership_events[0].frame ^= 1,
            _ => {
                a.after = Some(a.after.unwrap() ^ 1);
                step.ownership_events.clear();
            }
        }
        assert!(
            matches!(
                check(m, &forged, out, CAP),
                Err(Failure::SemanticMismatch(_))
            ),
            "mutation {mutation}"
        );
        forged[i] = t[i].clone();
    }
    // Alter the last request and all its matching byte fields together.
    // Require the MIR comparison itself to reject even at a tight limit.
    let a = forged[i].allocation_attempts.last_mut().unwrap();
    a.request.payload_bytes += 1;
    *a.after.as_mut().unwrap() += 1;
    let event = forged[i].resource_events.last_mut().unwrap();
    event.payload_bytes += 1;
    event.charge += 1;
    assert!(matches!(check(m,&forged,out,CAP),
        Err(Failure::SemanticMismatch(d)) if d.message==crate::p2_cost::MISMATCH));
    // Changing only the output leaves both resource audits valid.
    let mut wrong = out.to_vec();
    wrong.push(b'!');
    assert!(matches!(
        check(m, t, &wrong, CAP),
        Err(Failure::SemanticMismatch(_))
    ));
    println!(
        "\nJOINT {} {} {} {}",
        t.len(),
        report.attempts.committed,
        report.attempts.bytes,
        used
    );
    report
}
