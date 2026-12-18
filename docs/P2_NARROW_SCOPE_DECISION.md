# Decision draft for the first P2 proof slice

**Status: PENDING REVIEW AND OWNER AUTHORIZATION**

## Proposed decision

Authorize a first P2 feasibility checkpoint for PO-01 and the normal-edge portion of PO-02. Use already verified MIR executed through `PreparedMir::run_general` from the standard entry with one frame and uninitialized slots. Treat the resulting correspondence as input to GAP-11. The broader exceptional-edge and root obligations remain open. [P1 proof proposal](P1_PROOF_SCOPE.md) · [Production proof obligations](../requirements/PRODUCTION_PO_CLOSURE.md) · [GAP register](../requirements/GAP_CLOSURE.md)

| Boundary | Proposed first slice |
|---|---|
| Programs | Finite acyclic control flow and nonrecursive calls. Int and Bool values, with Unit represented by a return without a value. Execution stays within the existing fuel and call-depth limits. Output goes to an in-memory byte sink. |
| Instructions and edges | Int/Bool constants and copies, in-range checked Int addition, scalar output, and verified direct calls. Include jumps, Bool branches, normal returns with and without a value, and successful finish. |
| State and observations | Entry state, frame identity and order, block and instruction position, initialized scalar slots, call arguments and destination, return value, exact output bytes and terminal disposition. |
| Later review | Recursion, cyclic control flow, arithmetic failures, writer errors, depth and fuel refusal, diagnostic span parity, managed values, GC, cleanup, panic and result propagation. Separate dispatch paths and native AOT also need their own equivalence evidence. |

The current trace exposes the selected successor and recorded return transfer. The nested Unit witness also exposes caller resumption with no value transfer. The existing independent Rust oracle computes branch choices and checks projected steps, exact output and transfers in two candidate executions. Complete production scalar slot values and initialization state still require a justified source. Review that source before accepting a refinement claim. The current CTR/CPR models and their audits are inputs to the checkpoint. [Production entry](../src/mir.rs#L163) · [Oracle reuse](../evidence/p1-scalar-oracle-reuse/README.md) · [Unit return evidence](../evidence/p1-scalar-unit-return/README.md) · [Call-depth evidence](../evidence/p1-scalar-call-depth-boundary/README.md)

Production MIR verification accepts both a terminating loop and a terminating recursive call. Define the draft acyclic control-flow and nonrecursive-call preconditions separately from ordinary MIR verification. Include both exclusions in the checkpoint's test controls. [P1 boundary observation](../evidence/p1-scalar-admission-observation/README.md)

Two different unused scalar arguments can produce identical traces, return transfers and stdout. Bind caller argument values and callee parameter initialization at `Inst::Invoke`. Include the unused-argument pair as a control for that binding. [P1 call-argument observation](../evidence/p1-scalar-argument-visibility/README.md)

## Checkpoint acceptance

1. State the admitted instruction set and preconditions in a reviewable form. Identify the exact Rust source and build, the Lean statement, and the source of each projected runtime field.
2. Check initial-state correspondence, each admitted transition, and success termination. Verify predicate selection and argument, return and destination values from independently justified state. Compare exact output.
3. Reproduce true and false branches, normal scalar and Unit returns, and a nested call on the verified entry. Demonstrate that inputs outside the slice are excluded by the stated admission conditions. Capture commands, exit codes, toolchains and proof dependencies.
4. Report a feasibility failure if an essential runtime field cannot be bound to the relation. Review the resulting evidence before broadening the slice. PO-01, PO-02 and GAP-11 retain their full closure requirements.

## Authorization record

| Decision field | Current entry |
|---|---|
| Technical disposition and amendments | PENDING |
| Owner scope disposition | PENDING |
| Separate P2 start authorization | PENDING |

Record the exact approved wording, reviewer identity, date and commit when resolved. P2 implementation begins after the required review and explicit start authorization. The first-batch criterion signatures follow their existing acceptance path. [P1 critical path](../evidence/p1-critical-path-decisions/README.md)
