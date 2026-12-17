# SELF-052 — Authenticated crash recovery across authority epochs

Executed locally on 2026-12-16: **270/270 PASS**, 18 trials, 15 checks each. Three epochs (25,26,27) × three interruption stages (before begin, after write before commit, after commit) × two repetitions. Synthetic Ed25519 keys, SQLite WAL + synchronous FULL, subprocess os._exit, reopened integrity/history/key/refusal checks. Controls: stale or retired authority where applicable, wrong predecessor, invalid signature, replay/wrong-predecessor rejection, history unchanged and durable refusals.

The initial run failed because the test incorrectly treated K25 as retired when its rotation had not committed. The negative control was corrected; the full run passed. In that uncommitted case the control uses a wrong-predecessor refusal rather than claiming K25 is retired.

Executable SHA-256: fd4943ca6eb40b15143abdc6ef2f554d885dd30bee5a20f925e949449a287aea
Results SHA-256: 6fd961cf222535d87513e772923e2a77e3feb93c3614ddde44d0a98ab16d9496

Limits: no physical power loss, no independent custody, no external finality; GitHub Pages unverified. Full executable and results available as conversation artifacts, not in this commit.
