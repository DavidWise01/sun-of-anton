# SPARK-005R1 qualification boundary

## Purpose
Maintain a root-authority-signed lifecycle registry for reviewer, witness and retainer public keys, then collect separate signed witness acknowledgements over an externally retained SPARK-004 custody pin.

## Key lifecycle registry
- Fixed 186-byte Ed25519-signed key-event records.
- Root authority key is supplied out-of-band and pinned by the caller.
- Roles are Reviewer, Witness and Retainer.
- Actions are Enroll and Revoke.
- Sequence, monotonic logical tick, predecessor hash, authority public key and strict signature verification are enforced.
- Create-only numbered records, file/directory synchronization, and exact readback.
- Duplicate enrollment, revoke of inactive keys, repeated revocation, authority substitution, non-monotonic ticks and capacity overflow fail closed.
- The registry can be reconstructed from signed events; revocation does not erase historical enrollment.

## Independent witness acknowledgements
- Fixed 264-byte signed records bind the custody Pin, key-registry Pin, witness key, logical tick, one-use challenge and predecessor hash.
- A witness key must be currently enrolled when signing; historical records verify against the key's active-at-that-tick history.
- Challenge markers and numbered ack records are create-only and must match exactly.
- `verify_quorum` requires a specified number of distinct registered witness keys to attest the same custody Pin.
- The acknowledgement log is separate from the review receipt journal.

## Trust and failure boundaries
- A distinct public key does not prove a distinct person, organization, machine or custody domain.
- Root authority enrollment is one trust root; independent governance of that root remains external.
- The caller supplies and independently retains the SPARK-004 Pin. A signed witness ack does not itself prevent rollback of the source journal.
- A failed witness-ack write may consume its challenge; this increment fails closed and does not automatically repair/reissue orphan markers.
- Single-writer Unix directories are assumed. No distributed multi-writer atomicity or cross-host crash qualification is claimed.
- No legal entitlement, reviewer authority, payment or external finality is conferred by these records.

## Tests implemented
Six Rust tests cover key enrollment/revocation, duplicate/repeated lifecycle rejection, two-witness quorum, unregistered/revoked witness rejection, challenge replay, signature mutation and stale pin, root-authority substitution and capacity bounds. Static contract test is `tests/spark-authority.mjs`.

Full Cargo, repository-wide qualification and Pages deployment must pass before SPARK-005R1 is called qualified.

## SPARK-005R2 — Multi-reviewer journal integration
- SPARK-004 exposes registry-aware receipt verification, append, observation and recovery methods.
- Every reviewer receipt is checked against the root-authority-signed key lifecycle at the receipt's own logical review tick.
- Historical receipts remain verifiable after later key revocation.
- A key revoked before a proposed review tick cannot append a new receipt.
- The caller must supply the current externally retained key-registry Pin to observe, append or recover; a stale registry Pin fails closed.
- A single key cannot be simultaneously enrolled as Reviewer, Witness or Retainer.
- The browser journal remains an in-memory demonstration; multi-reviewer signing is native Rust only.
