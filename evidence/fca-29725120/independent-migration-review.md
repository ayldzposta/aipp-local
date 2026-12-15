# Independent local migration acceptance

The project owner commissioned a second reviewer on 10 December 2026. The reviewer independently checked the archived and live migration evidence and returned **ACCEPTED_SCOPED** for the .120 assessment in a separate worktree. The owner authorized FCA contingent on that decision.

| Artifact or check | Independent result |
|---|---|
| Accepted source ZIP | `AIpp_Compiler_v0.1.29.7.2.5.119-Fix1.zip`, SHA-256 `d82c0384007d291930f89f9872d6d50e744a85f94b837466aefb81c77aea81b2` |
| Accepted evidence ZIP | `audit-history/aiplus-evidence-29725119.zip`, SHA-256 `ef8fbad1dea94c80cedfe46e0f214bae986b5584940ca7fffb5688f4a053f48a`, manifest 303/303 |
| Fresh migration ZIP | `evidence/local-migration-29725119.oK6z5EF6/aiplus-evidence-29725119.zip`, SHA-256 `acd9f2a5ecbe130dc9025b8bc16a0961fff0f82c5be5a3e0dff27638894c955e`, manifest 303/303 |
| Local Git baseline | Root commit `9bec66887555cf2b536c910904c1181c0298b27e`, 1,198 archive paths, file bytes and executable flags matched, strict Git object check passed |
| Live source bindings | 852/852 source entries and 15/15 Phase A source bindings |
| Legacy paths | Byte-identical copies 156 verification scripts, 80 archived evidence files and 52 earlier evidence files. Nine direct uploaded archive paths present. |
| Full Gate replay evidence | Gate exit 0, log writer exit 0, 298/298 functional checks, 148 public and 169 extended exact axiom-free records, 4,202 production cases and 4,458 historical cases |
| Local evidence manifests | 314/314 migration entries and 2/2 Git initialization entries |
| Independent targeted execution | PRP baseline, 3/3 adversarial tests and shell syntax passed. VS Code configuration parsed. Rust and Cargo 1.75.0, Lean 4.19.0 commit `6caaee842e94`. |
| Primary worktree | 634 staged additions outside the accepted source archive, including 288 legacy copies, 319 evidence entries, 18 Python caches and nine other local files. Root SRS byte-identical to the bound SRS. |
| Decision scope | Isolated FCA assessment accepted. Release approval BLOCKED, ten production blockers and universal Rust proof OPEN. |

The Full Gate row refers to the recorded migration run validated by the reviewer. The accepted gate copy differs from the immutable gate script in the output directory assignment. The prior migration report's missing-Git finding is superseded by the verified archive import. The .119 ZIP remains outside the archive-derived Git tree and is read from its verified local path. This assessment decision carries no production attestation.

The source commit and accepted archive are the provenance roots for FCA. Local staged additions are outside the assessment worktree. [FCA verification](verification.log) · [Traceability evidence](traceability-verification.log)
