# G4 MIR candidate replay

The 2026-12-19 technical run on verification/full-gate-v2 at db00d7e958faab550a278b94062d0194ae66abdc passed with exit 0. Baseline .119-Fix1 at 9bec668. The first attempt at a187c7b exited 1 before verification because the capacity check referenced an unimported module. Both logs are preserved.

The historical checker validated 303 entries and 852 sources. All 58 historical prerequisites and three PRP unit tests passed. The candidate had 853 sources, 785 tests per configuration across five configurations, 298 functional checks, 148 public and 169 extended axiom-free records, 4,458 historical rows and 4,202 rows each for ordinary and discarded results. Five gate control tests passed on the extracted copy.

The release producer exited 1, atomic evaluation exited 2 and CTR Fix1 exited 0. All ten blockers remain open. G5 pending, production BLOCKED, both freezes active, no normative promotion, zero GAP or PO closures. See [protocol](../../../docs/FULL_GATE_V2.md).

From the verification checkout with a fresh temporary directory in tmp, run

~~~bash
(cd evidence/full-gate-v2/db00d7e && sha256sum -c SHA256SUMS)
python3 -m zipfile -e evidence/full-gate-v2/db00d7e/packet.zip "$tmp"
python3 -B scripts/verify_gate.py "$tmp/packet2" ec558e79325cd8c46cb08c10ade9b922f1074c947af93957d5d0f20b2c691079
GATE_PACKET="$tmp/packet2" python3 -B scripts/test_full_gate.py -v
~~~
