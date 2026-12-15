# P1 FR-035 nested frame cleanup

Five paired CLI fixtures give each of two active frames distinct cleanup markers. The interpreter and MIR agree on exact order and diagnostic spans. Normal fallthrough resumes the caller before caller cleanup. Explicit return, propagated Err and single panic show inner cleanup before outer cleanup, with LIFO order within each frame. A second panic in inner cleanup suppresses the remaining inner and outer markers and reports the second panic site with exit 1.

The observations supply a candidate nested-frame boundary for FR-035-A/B and extend the single-frame ERR-003 replay. The exact order is established for the five sources. ECF production proof and signed fixture binding remain open.

Run `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-fr035-nested-cleanup/replay.py target/debug/aiplus`.
