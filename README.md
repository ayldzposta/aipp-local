# v0.1.29.7.2.5.5.1 — Evidence Integrity & Replay Hardening

See docs/ERH2972551.md for scope and limitations.

# AI++ v0.1.29.7.2.5.4 — Pushdown Saturation & Root Invariant Verification

Partial development candidate; Rust compilation and tests NOT RUN. R1 APPROVAL BLOCKED. See [ECS scope and limitations](docs/ECS297252.md). Run `bash verify-local297252.sh`.

# AI++ v0.1.29.7.2.5.1 — Unified Cleanup Verification & Unwind Closure

Partial Rust development candidate; compilation and Rust tests NOT RUN. R1 APPROVAL BLOCKED. See [implementation and limitations](docs/UCV297251_IMPLEMENTATION.md) and [verification](docs/UCV297251_VERIFICATION.md). Run `bash verify-local297251.sh` locally.

# AI++ v0.1.28 — stabilization increment 1

See docs/STB28.md for scope and open work. Run `bash verify-local28.sh` on Linux with Rust 1.75 installed. No CPU profile changes required. Evidence: ~/Desktop/aiplus-evidence-28.

# AI++ Compiler v0.1.27.7
Experimental candidate (Cargo version 0.1.27-hotfix.7). See docs/MEM277.md. Fixed GC remains default. No debt closed.
Run bash verify-local277.sh from the extracted directory on Linux with Rust 1.75, Cargo, Python 3 and the v0.1.26 reference binaries built as in v0.1.27.6. Evidence is saved to ~/Desktop/aiplus-evidence-277. Performance gate failures are retained. No new dependencies.

## v0.1.27.10 candidate
See docs/PAYLOAD2710.md and run `bash verify-local2710.sh`.

## v0.1.27.11
Arena dense live-slot sweep candidate. See docs/GC2711.md. Run `bash verify-local2711.sh`.

## v0.1.27.12
See docs/PERF2712.md. Run `bash verify-local2712.sh`.

## v0.1.27.13
See [STAB2713](docs/STAB2713.md). Run `bash verify-local2713.sh`.

## v0.1.27.15
See docs/STAT2715.md. Run `sudo python3 conformance/cpu_profile.py run 7 bash verify-local2716.sh quick` first. Full and gc are explicit modes. Root CPU evidence is stored in /var/lib/aiplus-cpu-profile/.

### v0.1.27.16
Small Arena sweep reverse traversal (32 live objects or fewer). See docs/GC2716.md. Diagnostic GC mode first; no performance approval implied.

## v0.1.27.17
See docs/SWP2717.md. Diagnostic-only batch candidate; normal GC unchanged.

## v0.1.27.18
Experimental mortality collector; see docs/REC2718.md. Run verify-local2718.sh gc.

## v0.1.27.19
Experimental independent reclamation ablation: see docs/SPR2719.md. Run verify-local2719.sh gc.

## v0.1.27.20
See docs/WHV2720.md and verify-local2720.sh. Experimental features only.

## v0.1.28.1 Resource Safety Closure
Incremental candidate; see docs/RSC281.md. Run `bash verify-local281.sh` without sudo. Static alias analysis and VM-wide alias accounting remain open.

## v0.1.28.2
Diagnostic resource analysis: `cargo run --offline --example resource_analysis -- path.aipp`. See docs/SRA282.md. Run `bash verify-local282.sh`.

## v0.1.28.3 (0.1.28-hotfix.3)
Diagnostic normal-CFG flow analysis (`flow_resource::analyze`) and opt-in shared budget partition. See docs/FSA283.md. Run `bash verify-local283.sh`. Not a production approval.

## v0.1.28.4
Exceptional control flow development candidate. See docs/ECF284.md; run bash verify-local284.sh.

## v0.1.28.5 — Runtime Security & Stress Closure
Stress regression candidate; see docs/RSS285.md. Run `bash verify-local285.sh`.

## v0.1.28.6
Atomic evidence inventory and fail-closed candidate mapping. See docs/AEC286.md.

## v0.1.29.1 — Normative Scope & Acceptance Criteria
See docs/RCC291.md. Run `bash verify-local291.sh`. Approval remains blocked.

## v0.1.29.2
Evidence Gate & Approval State Machine: see docs/EGA292.md.

Functional Requirement Conformance: see docs/FRC293.md.

## 0.1.29.4
See docs/RSC294.md; run bash verify-local294.sh.

## v0.1.29.5
See docs/NPC295.md for candidate NFR measurements and limitations.

## v0.1.29.5.1
Native measurement integrity tooling; see docs/MIC2951.md.

## v0.1.29.6 — FAC candidate
See docs/FAC296.md. Compiler SemVer unchanged. Run bash verify-local296.sh.

See docs/EAM297253.md for candidate scope and limitations.

See docs/PSV297254.md for partial candidate scope.

## v0.1.29.7.2.5.5
Partial TSR candidate; see docs/TSR297255.md. Rust verification pending.

## v0.1.29.7.2.5.6
Diagnostic lifecycle ledger and independently derived slot obligations: see docs/DCR297256.md. ECF remains open.

### v0.1.29.7.2.5.7
Diagnostic independent liveness and safepoint audit candidate; see docs/ILS297257.md. ECF remains open.

### 0.1.29-rc.7.2.5.8
Diagnostic heap provenance candidate; see docs/EHP297258.md. ECF remains open.

## v0.1.29.7.2.5.9
See [IES development scope](docs/IES297259.md). ECF remains open.

### USC development candidate
See [USC2972510](docs/USC2972510.md). New Rust tests require MSRV execution; no normative promotion.

ESL diagnostic increment: see docs/ESL2972511.md.

TEF: see [diagnostic scope](docs/TEF2972512.md).

TCL: see [diagnostic scope](docs/TCL2972513.md).

RTW diagnostic scope: [RTW2972514](docs/RTW2972514.md).

LPC diagnostic scope: [LPC2972515](docs/LPC2972515.md).

- [RLE diagnostic lifecycle correspondence](docs/RLE2972516.md)

ELR diagnostic scope: [ELR2972517](docs/ELR2972517.md).

RIR: [Root Identity & Return Correspondence](docs/RIR2972518.md).

TOR: [allocation transaction accounting](docs/TOR2972519.md).

OLF: [restricted failure correspondence](docs/OLF2972520.md).

ROC: [restricted runtime allocation ownership](docs/ROC2972521.md).

MAC: [restricted multi-allocation and abort conservation](docs/MAC2972522.md).

CFR: [restricted concrete failure correspondence](docs/CFR2972523.md).

FCS: [restricted failure causality](docs/FCS2972524.md).

FRS: [restricted failure regression](docs/FRS2972525.md).

- [SLR 2972526](docs/SLR2972526.md) — implementation, Rust verification pending.

- [AFC 2972527](docs/AFC2972527.md) — implementation candidate, Rust verification pending.

- [IFP 2972528](docs/IFP2972528.md) — restricted prediction candidate, Rust verification pending.

- [CFP 2972529](docs/CFP2972529.md) — multi-block prediction candidate, Rust verification pending.

- [MFP 2972530](docs/MFP2972530.md)

- [EFP restricted exceptional prediction](docs/EFP2972531.md)

- [ECA 2972532 assessment](docs/ECA2972532.md)

- [HSR 2972533](docs/HSR2972533.md)

- [CPI 2972534](docs/CPI2972534.md)

- [RCA 2972535](docs/RCA2972535.md) — candidate, Rust verification pending.

### ECR 2972536

[ECF closure review](docs/ECR2972536.md) and [machine-readable findings](conformance/ECR2972536.json). ECF remains OPEN; no normative promotion. Rust source unchanged from RCA.

PVA: [Payload Value Authentication](docs/PVA2972537.md).

[RTA review](docs/RTA29725371.md) — partial, verification pending.

[NCI review](docs/NCI2972538.md) — verification pending.

- [ICH restricted collection history](docs/ICH2972539.md)

- [HDA 29725391](docs/HDA29725391.md) — partial historical destination authentication.

- [ACA diagnostic assessment](docs/ACA2972540.md)

- [ECP finite abstract certificate](docs/ECP2972541.md)


ECR2 review: [ECF final closure review](docs/ECR2_2972542.md). ECF remains open.

ITS: [bounded independent transition semantics](docs/ITS2972543.md).

- [DLC 2972544 — bounded dynamic lifecycle conservation](docs/DLC2972544.md)

- [RRF 2972545 — bounded fallback root audit](docs/RRF2972545.md)

- [FRC 29725451 — natural fallback eligibility](docs/FRC29725451.md)

- [PAC diagnostic contract](docs/PAC2972546.md)

- [PRC diagnostic conservation](docs/PRC29725461.md)

- [TAC bounded transfer authentication](docs/TAC2972547.md)

- [IPV verification scope](docs/IPV2972548.md)

- [ECR3 closure reassessment](docs/ECR3_2972549.md)

## FSS (draft)
See [formal semantic contract](docs/FSS2972550.md) and `formal/FSS.lean`. Separate Lean check: `bash formal/check.sh`. Kernel verification pending.

## CRP
Restricted model simulation draft: [CRP contract](docs/CRP2972551.md). Run `bash formal/check-crp.sh`.

## LCP .52
Scoped lifecycle proof candidates; run `bash formal/check-lcp.sh` then `bash verify-local2972552.sh`. See docs/LCP2972552.md.

## v0.1.29.7.2.5.53 — RSP
See docs/RSP2972553.md. Run `bash formal/check-rsp.sh` then `bash verify-local2972553.sh`. Kernel verification pending.

## v0.1.29.7.2.5.53 — RSP
Scoped root soundness candidates: see docs/RSP2972553.md. Run formal/check-rsp.sh and verify-local2972553.sh. No normative promotion.

## RAP v0.1.29.7.2.5.54
Scoped aggregate resource accounting model; see docs/RAP2972554.md. Run formal/check-rap.sh then verify-local2972554.sh. Kernel verification pending.

## ATP 2972555
Scoped formal transfer candidates; see docs/ATP2972555.md. Run bash verify-local2972555.sh with Lean 4.19.0 and Rust 1.75.0.

## IFA .56
Review-only formal audit; see docs/IFA2972556.md. Run verify-local2972556.sh. No normative promotion.

## ECR4 .57
Review-only closure reassessment; see docs/ECR4_2972557.md. Run verify-local2972557.sh. ECF remains OPEN.

## PCR .58
Diagnostic scalar MIR correspondence; see docs/PCR2972558.md. Run verify-local2972558.sh. ECF remains OPEN.

LCC .59: bounded lifecycle composition tests; see docs/LCC2972559.md and verify-local2972559.sh. ECF remains OPEN.

### PRC .60
See docs/PRC2972560.md and conformance/LCC_ACCEPTANCE_2972559.json. Run verify-local2972560.sh.

### TRC .61
See docs/TRC2972561.md and conformance/PRC_ACCEPTANCE_2972560.json. Run verify-local2972561.sh.

### ARC .62
See docs/ARC2972562.md and conformance/TRC_ACCEPTANCE_2972561.json. Run verify-local2972562.sh.

### CFA .63
See docs/CFA2972563.md. Run formal/check-cfa.sh and verify-local2972563.sh.

## ECR5 .64
Review only; see docs/ECR5_2972564.md.
