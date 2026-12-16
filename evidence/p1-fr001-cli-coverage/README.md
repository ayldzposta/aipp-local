# QG-15 candidate FR-001 syntax coverage

The bound FR-001-A criterion covers successful parsing of a valid `main` with `print`. Its three passing sources leave the required negative and boundary groups empty. FR-001-B already covers missing-brace rejection and is evidence-ready in the unsigned gate. [Criterion definitions](../../conformance/ACCEPTANCE_CRITERIA.json) · [Existing parser and heap controls](../p1-qg15-atomic-oracles/README.md)

| Check | Observed result on the CLI |
|---|---|
| Valid LF and CRLF with no final newline | Both parse, and both execution modes print `3\n`. AST output is equal after normalizing only source byte spans. The original AST ends at byte 21 for LF and byte 23 for CRLF. |
| Missing final brace | `syntax`, `check`, `run` and `run-mir` all return exit 1, empty stdout and PAR001 at the original input EOF, byte 20 for LF and byte 22 for CRLF. |
| Valid syntax with invalid Int assignment | `syntax` accepts it. Semantic checking and both execution modes reject it with SEM003 at bytes 20..23 and emit no stdout. |

The trial retains the bound positive observations, assigns the no-final-newline pair to a proposed FR-001-A boundary group, and proposes leaving the parser refusal under FR-001-B. The existing coverage function accepts the proposed shape with the negative group excluded. Removing either boundary observation makes it incomplete. The imputed unsigned criterion state is PARTIAL. The boundary observations use the current debug CLI. The archived positive results supply context for an in-memory coverage check. A new gate binding needs reviewed oracles, executable identity and a single registered evidence set.

The reviewer must approve the positive-only parse-success interpretation, the EOF boundary oracle and the FR-001-B rejection split. FR-015-A and the remaining QG-15 blocker inputs are still open.

```sh
export RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1
cargo build --locked --offline --bin aiplus
python3 -u evidence/p1-fr001-cli-coverage/replay.py target/debug/aiplus \
  evidence/p1-full-gate.fMvNkx7g/aiplus-evidence-29725119.zip
```

The log records 20 CLI observations, 21 lexer and parser tests and verification of the preserved Full Gate for source snapshot `ea50ca4`. [Commands and observed results](verification.log)
