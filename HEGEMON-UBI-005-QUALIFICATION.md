# HEGEMON-UBI-005 qualification boundary

## Purpose
Construct an append-only, observation-only equal-dividend proposal from opaque pseudonymous beneficiary tags. No personal names, addresses, account numbers, bank details, or payment credentials are accepted by the data structure.

## Inputs
- 32-byte opaque beneficiary tag.
- Affirmative eligibility attestation supplied by a separate human/institutional process.
- Opening common-pool balance and protected reserve.
- Target equal amount per eligible beneficiary.
- Human authorization record reference, approval assertion, and total distribution ceiling.

The module does not authenticate the attesting authority, determine statutory eligibility, resolve appeals, or validate the legal sufficiency of an authorization record.

## Invariants
1. Registry must be nonempty.
2. Zero and duplicate beneficiary tags are rejected.
3. Every included eligibility attestation must be affirmative.
4. Every eligible person receives the same whole-unit proposal.
5. Distribution cannot exceed spendable pool after the protected reserve.
6. Distribution cannot exceed the supplied human authorization ceiling.
7. Closing pool balance cannot fall below the protected reserve.
8. The batch commitment is order-independent and changes when the pseudonymous population or financial terms change.
9. The result explicitly records that settlement has not been executed.

## Commitment
SHA-256 domain separator: `ANTON/UBI/DIVIDEND-BATCH/1`. The canonical commitment includes the authorization reference, count, equal amount, total, opening pool, reserve, and sorted 32-byte opaque beneficiary tags. It does not expose the tags in the returned batch.

The commitment is an integrity checksum, not proof of identity, eligibility, consent, legal authority, or payment.

## Tests implemented
Eight Rust tests cover equal distribution and reserve conservation, indivisible remainder retention, duplicate/zero tag rejection, nonaffirmative eligibility, absent human approval, reserve/authorization ceiling failures, order-independent commitments and changed-population detection, and empty registries.

## Deployment boundary
No bank, treasury, government benefits system, identity registry, or payment rail is connected. Cargo CI and live Pages deployment must pass independently before native/hosted qualification is claimed.
