# P1 project import budget boundaries

Three independent fixture pairs test import depth, number of distinct project files, and module byte length. Project discovery and project checking both accept depth 64, 256 files including the entry, and a 1,048,576-byte module. One unit beyond each boundary returns exit 1 and the exact MOD005 diagnostic. Positive discovery outputs also verify the full expected path list and order.

The input shapes isolate each limit. These checks are candidate MOD-001 and RSS-13 evidence. They do not establish a whole-process memory bound or cover every import graph. P1 gate bindings remain unchanged.

Replay with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-mod001-project-budgets/replay.py target/debug/aiplus`.
