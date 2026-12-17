# SELF-051 — Crash-interrupted multiepoch recovery

Actual local qualification: 9 trials, 72/72 assertions PASS. Three transitions (25→26, 26→27, 27→28) crossed three process termination boundaries: before BEGIN, after uncommitted writes, after COMMIT. Each trial checks process exit, recovered epoch, SQLite integrity, refusal preservation, history length, exact retained prefix, full history content and monotonicity. SQLite WAL + synchronous FULL. An initial 72-trial attempt timed out; only the 9-trial rerun is qualified.

Source SHA-256: 208359ed38a3dba1418d0a8574f87055dd37fc5005d3a0b7415d8fd1b2efeb37
Results SHA-256: ff1272024d8926d873d1a27a3c72dd34545aa1da52aceda10af0e8b3eaffec9a

Limitations: this harness does not exercise signatures, authority authorization, physical power loss, independent custody or external finality. GitHub Pages unverified. Full source/results not committed with this note.
