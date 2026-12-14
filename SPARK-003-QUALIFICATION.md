# SPARK-003 qualification boundary

## Purpose
Record human proposal-review outcomes as append-only, hash-chained receipts. Review is not legal approval, an eligibility determination, or settlement authority.

## Decisions
- `AdvanceToNextHumanReview`: move a proposal to another human review stage.
- `ReturnForCorrection`: preserve the current receipt; submit corrected content under a new proposal commitment for a later review.
- `DeclineProposal`: record a declined proposal.
- `Defer`: retain the proposal for later consideration.

No decision outcome authorizes a payment. Every receipt has `settlement_authorized = false`.

## Receipt fields
Each receipt binds the sequence number, proposal commitment, reviewer-record reference, decision code, controlled reason code, monotonically increasing logical review tick, prior receipt hash and its own SHA-256 hash.

Domain separator: `ANTON/SPARK/GOVERNANCE-RECEIPT/1`.

The reviewer reference is a string reference supplied by the caller. It is not cryptographically authenticated and does not prove identity, role or legal authority. The browser requires an explicit user confirmation but cannot independently prove that a human review occurred.

## Append-only behavior
- DecisionLog has a configured capacity.
- Duplicate decisions for the same proposal commitment are rejected.
- Review ticks must increase monotonically.
- Corrections require a new proposal commitment; earlier receipts remain in the log.
- Verification recomputes sequence numbers, prior links, decision data and receipt hashes.
- Capacity exhaustion fails closed; no overwrite or deletion operation is provided.

## Persistence boundary
The native Rust DecisionLog is an in-memory data structure in this increment; persistent storage, crash recovery and independent custody are not implemented. The SPARK browser journal is also in-memory only and is cleared when the page is reset/reloaded. Its SHA-256 chain is a demonstration, not durable evidence storage.

## Tests added
- Rust tests cover append, chaining, correction as a new commitment, missing human review, missing references, empty proposal commitments, duplicate proposals, non-monotonic ticks, capacity exhaustion and tamper detection.
- `tests/spark-governance.mjs` checks the static contract.
- `tests/spark-governance-ui.mjs` checks the human-review gate, distinct outcomes, one-decision rule and browser chain verification.

The full root qualification workflow includes these tests. CI and live Pages deployment must pass independently before SPARK-003 is called qualified.
