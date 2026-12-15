# P1 MEM-002 copy and rebinding observations

The interpreter and MIR agree on eight CLI observations. A scalar copy keeps its original value after reassignment. Rebinding a list variable leaves the other binding on the original value. In both a direct list copy and a copied record field, push returns a longer list and the prior lists keep their previous length.

The CLI cases check visible behavior. Persistent push and equal reads cannot distinguish shared list identity from equal copies. The separate trc2972561 test suite exercises exact managed identity and altered transfer traces on MIR. These finite results leave the general MEM-002 and PO-09 correspondence open.

Replay with Rust 1.75.0 using `cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-mem002-copy-semantics/replay.py target/debug/aiplus`.
