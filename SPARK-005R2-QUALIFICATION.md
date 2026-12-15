# SPARK-005R2 qualification boundary

## Multi-reviewer receipt integration
SPARK-004 now offers registry-aware operations:
- `verify_receipt_with_registry`
- `observe_with_registry`
- `append_with_registry`
- `recover_with_registry`

Each operation is tied to the caller-supplied current reviewer-registry Pin. A stale or substituted registry high-water fails closed. Every receipt's reviewer public key must have been enrolled in the Reviewer role at or before the receipt's logical review tick, with no revocation at or before that tick. A later revocation does not invalidate a historical receipt signed while the key was active.

The current external registry Pin must be retained independently by the caller. This does not itself provide a networked pin witness.

## Role separation
A public key cannot be simultaneously enrolled under Reviewer, Witness or Retainer. Key lifecycle remains root-authority-signed and append-only. Distinct keys still do not prove distinct people or organizations.

## Added tests
- Multiple reviewers append to a single receipt chain.
- Earlier receipt remains valid after subsequent reviewer revocation.
- Revoked reviewer cannot create a later receipt.
- A key not enrolled at its review tick is rejected.
- Stale reviewer-registry Pin is rejected.
- Single key cannot occupy multiple roles.
- Historical witness acknowledgements remain valid after a later revocation, but new acknowledgements by the revoked key are rejected.

## Qualification boundary
These are source-level test additions. Native Cargo and the full repository qualification pipeline must pass before R2 is called qualified. Browser UI remains a non-native demonstration and is not the multi-reviewer custody runtime.

## Temporal ordering
Reviewer receipt and witness acknowledgement appends must advance strictly beyond the latest signed key-registry event tick. This prevents a newly written action from backdating itself before a later enrollment or revocation. Historical verification uses the key state effective at the receipt's own tick, rather than current active status.

## R2 retest corrections (2026-12-14)
The first R2 full native run compiled the new modules and executed 311 tests: 309 passed and 2 failed. One failure was a resource-account test fixture with a starting donor balance above its declared capacity; its donor capacity is corrected to make the fixture valid. The other was a SPARK pre-enrollment test passing an old registry pin while expecting only a time-order rejection; the test now passes the current registry pin while attempting a review tick before enrollment. Both changes are source/test corrections and require another full Cargo run.

The pre-enrollment regression separately checks both a backdated action from a key that is later enrolled and a post-enrollment logical tick signed by an unrelated, unregistered key.
