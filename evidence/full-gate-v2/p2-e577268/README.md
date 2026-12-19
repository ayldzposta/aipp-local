# P2 cleanup, double fault and frame retirement

AI++ .119-Fix1 candidate on formal/p2-cleanup-unwind. Scope is partial technical evidence for PO-01, PO-02, PO-05 through PO-08 and GAP-11. The accepted baseline, production code and historical formal sources remain unchanged.

## Model

A fixture defines a caller-to-callee chain and each frame's defer registrations in source order. Registration keys pair a frame ID with a monotonically assigned registration ID. The driver generates AI++ source and a Lean schedule input from that fixture. Lean computes dispatches starting with the innermost frame and latest registration. It models printing one digit, explicit file close, status output and a secondary division failure or panic. The schedule begins at the primary fault. A second fault stops dispatch and aborts the outstanding registrations. The abort ledger is reported in the runtime's outer-to-inner order. Frames present at abort are distinguished from frames removed by the normal unwind loop.

| Theorem in Cleanup | Scope |
|---|---|
| dispatchPrefix | Started registrations form a prefix of scheduled dispatches. |
| unhandledDrains | On Unhandled all scheduled cleanups complete and all frames pop in order. The primary code is preserved. |
| registrationsAccounted | Completed keys followed by reversed aborted keys recover the scheduled keys. |
| stackAccounted | Popped frames followed by frames at abort recover the planned pop order. |
| doubleFaultStops | On a failing handler the suffix starts no more handlers, completes none, pops no more frames and reports the secondary code. |
| staysClosed | A closed handle stays closed in the single-handle model. |
| noRedispatch | Distinct scheduled keys imply distinct dispatches. |
| noDoublePop | Distinct scheduled frame IDs imply distinct pops. |

The uniqueness premises are checked by Lean for each fixture. The first proof attempt used the standard reverse involution and exposed propext through the axiom audit. The final proof uses structural reversal and a direct induction. The driver checks every axiom record exactly.

## Observation boundary

The Rust interpreter, PreparedMir::run_general and the exceptional trace entry must agree on output and diagnostics including byte span. The production cleanup audit checks lifecycle ordering, registration provenance and active frames. Terminal validation checks conservation. Removing one registration event must fail the audit for each test. The temporary build records actual unwind pops, frames present at abort and explicit close status. The original and temporary builds must agree on the projected trace, output and error. The final diagnostic site is checked against the fixture, including which failure wins when both codes are RUN002 or both are RUN006.

In 12 programs, six runs reached Unhandled and six reached Aborted. Of 42 registrations, 30 started, 24 completed and 18 were aborted. The aborted set includes handlers that had started. Fifteen frames popped explicitly and 11 remained at the instant of abort. Eight altered certificates were rejected. Logs cover the existing 15 arithmetic error cases and 18 normal scenarios. Their event/state and program files matched the prior 0c52227 evidence. The four targeted Rust suites passed 39 tests.

A separate unmodified-library probe restricts the runtime to one file, opens Cargo.toml read-only and observes open counts at output boundaries and open/shared counts after return. It repeats each path 64 times through each of three engines. An abort before the close handler leaves the file open at the final write. All 576 executions ended with zero open handles, zero live shared states and zero shared bytes. Explicit cleanup and eventual release by the host runtime are distinct. The counter observations do not prove universal resource release.

The formal results concern the schedule model. Fixture generation, observation hooks and projection are trusted boundaries. The results do not cover arbitrary Rust execution, interruption of normal-return cleanup, recursive cleanup bodies, garbage collector root completeness or all resource errors. No obligation is closed or promoted. GC and feature freezes remain active. Independent acceptance is pending and production approval remains BLOCKED.

## Reproduction and scope

Technical Full Gate v2 ran at 7b6e1700be117b7f953afcd6d27e9fdec98f9848 on the .119-Fix1 MIR candidate. The G4 driver exited 0. All 58 historical checks passed, 853 sources matched, 785 tests passed per mode in five modes, and 298 functional checks passed. Lean validated 148 public and 169 extended records, 4,458 historical cases and 4,202 cases for each production path. Release producer exit 1 and atomic exit 2 were verified by CTR Fix1 exit 0 under the blocked approval protocol. Independent review remains pending.

The additional uniqueness proofs, file-counter probe and final targeted replay are at e5772684618782233dbed2e86d96787b972f82f4. G4 was rechecked against the unchanged candidate sources after these verification-only additions. The dedicated cleanup runner is separate from the G4 driver. Reproduce from the project root using the pinned environment and a fresh directory in tmp.

~~~bash
python3 -B scripts/p2_cleanup.py "$tmp/final"
cargo test --locked --offline --test cpr2972571 --test ilc2972573 --test mir_cleanup --test hardening
python3 -B scripts/p2_errors.py "$tmp/errors"
python3 -B scripts/p2_steps.py "$tmp/normal" --increment 41 --increment 65535
python3 -B scripts/p2_observe.py
~~~

Check SHA256SUMS from the project root. Extract replay.zip to a new directory in out. The ZIP includes the G4 packet, dedicated cleanup evidence, normal and exceptional regressions and command logs.

~~~bash
python3 -B scripts/verify_gate.py "$out/g4" 7efbb896f919313447729e7891133ebe562e71131a2db3f614872042ef1a32f7
GATE_PACKET="$out/g4" python3 -B scripts/test_full_gate.py -v
lean "$out/final/Cleanup.lean"
~~~
