# SELF-048 — Crash-safe authority rotation

Executed local synthetic Ed25519 + SQLite qualification: **432/432 assertions PASS**, 36 trials (12 normal, 12 before commit, 12 after commit). Epoch 25 key K25 rotates to epoch 26 key K26 atomically with W24→W25. After restart retired K25 refused, K26 extends W25→W26, replay refused, forged signature refused, database integrity and refusal retention checked.

Initial execution stopped on an incorrect expected refusal count (postcommit replay adds one refusal). Expectation corrected and complete qualification rerun PASS.

Executable SHA-256: f5c0cc5ef57f67e09f74ad9fcdd939e50526ba00e6b0abb0182d08ac5a7e8e31
Results SHA-256: 441aaa92e86e602e941539fccb492c1b53ba16196859874aaa922514762d9248

Limitations: synthetic identities, local process termination, no physical power-loss or independent custody evidence. GitHub Pages unverified. External finality HOLD.
