# SPARK-005R4 qualification boundary

## Purpose
Add a fourth persistent, signed retainer acknowledgement ledger. Every retainer receipt binds the exact reviewer-registry, review-journal and witness-log pins, and can be independently checked against the enrolled Retainer key lifecycle.

## Retainer record format
Fixed 304-byte records:
- bytes 0–7: SPKRET01 domain/version
- bytes 8–15: 1-based sequence
- bytes 16–55: review-journal count and SHA-256 head
- bytes 56–95: reviewer-registry count and SHA-256 head
- bytes 96–135: witness-log count and SHA-256 head
- bytes 136–167: retainer public key
- bytes 168–175: logical acknowledgement tick
- bytes 176–207: one-use challenge
- bytes 208–239: previous retainer-record hash
- bytes 240–303: Ed25519 signature over bytes 0–239

## Enforced invariants
- Retainer key must be enrolled under the Retainer role at the acknowledgement tick.
- Stored registry pin must equal the signed registry prefix effective at that tick.
- New acknowledgement tick must advance beyond the current key-registry head.
- Create-only numbered records and challenge markers.
- Strict signature verification, SHA-256 predecessor chain and exact challenge-marker readback.
- Unique challenge and retainer/pin-set receipt identity.
- Retainer quorum requires at least two distinct retainer public keys binding the same three upstream pins.
- Caller supplies and retains the current reviewer-registry Pin; caller also supplies the expected retainer-log Pin for append/observation.

## Four-ledger reconciliation
The reconciliation now includes:
1. Reviewer key registry.
2. Multi-reviewer signed decision journal.
3. Witness acknowledgement log.
4. Retainer acknowledgement log.

Expected pins include all four stores. The report sets all_four_ledgers_reconciled only after all four stores reconstruct exactly and both witness and retainer quorums match the same upstream pins.

## Qualification limits
- A distinct retainer key does not prove a distinct operator, organization, host, or physical custody domain.
- This implementation provides persistent signed retainer receipts on a trusted Unix filesystem; it does not deploy or verify another independent machine.
- Interrupted retainer challenge writes fail closed. This increment does not implement retainer orphan-marker recovery.
- cross_session_recovery_verified remains false.
- finality_verified remains false.
- No payment, legal entitlement, or settlement authority is granted.

## Tests
Five Rust tests cover signed retainer acknowledgements binding all upstream pins, persistence/reopen and two-key quorum; missing/unregistered key and stale registry rejection; wrong pins, replay and backdating; record and challenge mutation, and historical retainer validity after revocation with post-revocation signing denial. The static contract test is tests/spark-retainer.mjs. Four-ledger Rust integration tests live in src/spark_finality.rs.

Full Cargo, all static/browser qualification steps and Pages deployment must pass before R4 is qualified.


## SPARK-005R5 — Bounded retainer recovery
- `recover(root, registry_root, authority, retained_retainer_pin, current_registry_pin)` validates the externally supplied registry high-water and retained retainer prefix.
- The store permits recovery of exactly one complete signed challenge marker whose numbered record was not yet committed.
- Recovery validates its signature, enrolled Retainer key at the signed tick, upstream pins, successor sequence, predecessor hash, strictly increasing tick, challenge identity and unique retainer/pin-set identity.
- A partial challenge marker, multiple competing orphan markers, a second successor, stale pin, or mismatched registry fails closed.
- If the next numbered record is already complete and matches the retained prefix, recovery returns that one verified successor.
- The retainer challenge is consumed first; recovery never reissues the challenge or overwrites a record.

Eight Rust tests cover the original five custody cases plus complete orphan recovery, partial/multiple competing marker rejection, and an already-committed successor. The static test additionally asserts the recovery method and regression test names.

## SPARK-005R5 — Retainer recovery

The retainer store now supports bounded recovery using an externally retained RetainerPin and the current reviewer-registry AuthorityPin. It promotes a single complete signed orphan challenge marker to its create-only sequence file, or recognizes one already-committed successor. Partial markers, multiple competing orphans, stale pins, a second successor or mismatched predecessor fail closed.

The four-ledger verifier exposes recover_retainer_log, which checks the current registry pin before calling the retainer recovery method. This is local filesystem recovery; it does not establish another host or an independently operated storage service.

Eight retainer Rust tests cover the original custody cases plus complete orphan recovery, partial/multiple competing marker rejection, and one already-committed successor. The static retainer test checks the recovery API and regression test names.
