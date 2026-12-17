# SELF-050 — Historical rollback resistance across authority epochs

Local executed qualification: **456/456 PASS**, 24 synthetic trials, 19 assertions per trial. Authority chain K25→K26→K27→K28; retained history W24→W25→W26→W27→W28. Ed25519 signatures, SQLite persistent history, replay and stale-epoch refusal, invalid-signature refusal, incorrect-predecessor refusal, integrity and exact readback.

Initial harness failed because of incorrect successor numbering; fixed and full suite rerun PASS.

Source SHA-256: dcfcb90eeea602e991b97d8620395dde1e7153d5419271769dcb2607fc16fe1e
Results SHA-256: bee3604e07671cf991ff0e5212e517f06a0808594667c2ef7a152e6aac0f51fe

Scope: no process crash injection, physical power-loss, independent custody, or external finality. GitHub Pages unverified. Full source/results are conversation artifacts, not committed with this note.
