# SELF-047 — Authorized competing succession

Local qualification, 2026-12-16. Synthetic Ed25519 identities; 48 trials across normal, precommit and postcommit modes; 816/816 assertions PASS. The authorized key alone can advance W24 to W25-A. The separately signed unauthorized W25-B is refused. SQLite uses BEGIN IMMEDIATE, an epoch-key registry and a unique parent constraint. Each trial reopens the ledger, verifies integrity and refusal retention, retries the authorized proposal, and rejects invalid signature, wrong predecessor and stale epoch controls.

Qualification limitations: execution performed locally; executable and full JSON receipt are not included in this commit. No independent custody, physical power-loss testing, or external finality established. Pages deployment not verified. Next: publish exact executable and receipt with hashes, then rerun CI.
