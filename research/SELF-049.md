# SELF-049 — Competing authority rotation and rollback resistance

Executed locally: 36 concurrent trials (12 normal, 12 precommit, 12 postcommit), 432/432 checks PASS. Two different successor keys were proposed with signatures from the same authorized predecessor key. SQLite BEGIN IMMEDIATE and a unique predecessor constraint prevented double admission. Replays and invalid signatures were refused after restart.

Initial run failed due to an incorrect expectation that a refusal must preexist the replay tests. Corrected that assertion and reran all trials successfully.

Source SHA-256: 289fcbae76cc40986f46a9d8d7ad17b37926f1c15d76605e6f578edecb57380e
Results SHA-256: d1dec6bfd8aed1bbe5c8c10246c63835671be4593b1351bb3d08de12c6d83745

Limitations: synthetic identities; local process termination rather than physical power loss; no independent custody; GitHub Pages unverified; external finality HOLD. The full executable and results are conversation artifacts and not included in this Git commit.
