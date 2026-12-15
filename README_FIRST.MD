vscode proje dizinim bu olsun
/home/kuvars/Documents/Vipe_Coding_WS/aipp-local/

Önerdiğim lokal proje mimarisi

aipp-local/
├── .git/
├── .vscode/
├── AGENTS.md
├── Cargo.toml
├── Cargo.lock
├── src/
├── tests/
├── formal/
├── conformance/
├── audit-history/
├── docs/
├── evidence/
├── requirements/
├── scripts/
├── verify.sh
└── FINAL_ROADMAP.md


baseline: 0.1.29.7.2.5.119-Fix1
phase_a: ACCEPTED_SCOPED
phase_b: ACCEPTED_SCOPED
public_axiom_free: 148
extended_axiom_free: 169
production_replay: 4202
historical_replay: 4458
source_integrity: 852/852
phase_a_binding: 15/15
gc_freeze: ACTIVE
feature_freeze: ACTIVE
production_approval: BLOCKED
local_migration: GO



# AI++ Development Rules

- Rust MSRV: 1.75.0
- Lean: 4.19.0
- GC Freeze: ACTIVE
- Feature Freeze: ACTIVE
- Preserve historical evidence.
- Never modify accepted formal sources.
- Never bypass verification failures.
- Never introduce sorry or admit.
- Never weaken existing assertions.
- Never fabricate evidence.
- Run targeted verification after changes.
- Run Full Gate before milestone acceptance.
- Do not promote normative requirements
  without explicit approval.
- Prioritize GAP and PO closure.
- Production approval requires
  independent acceptance.



Yeni geliştirme iş akışı
1. Sen VS Code üzerinden geliştirme talimatı verirsin.
2. AI mevcut proje kaynaklarını inceler.
3. AI ayrı Git branch oluşturur.
4. AI Rust ve Lean kaynaklarını düzenler.
5. AI terminal üzerinden derleme yapar.
6. Hata varsa AI logu okuyarak düzeltir.
7. Targeted verification yeniden çalıştırılır.
8. Full Gate ve evidence paketi oluşturulur.
9. Sen nihai değişiklikleri inceler ve onaylarsın.













































































