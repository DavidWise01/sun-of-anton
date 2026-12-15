# SPARK-005R3 qualification boundary

## Purpose
Reconstruct and reconcile three append-only histories using caller-supplied expected pins: reviewer-key registry, signed review journal and witness-acknowledgement log.

## Inputs
- Root authority verifying key.
- Externally retained reviewer-registry Pin.
- Externally retained review-journal Pin.
- Externally retained witness-log Pin.
- Required distinct-witness count (minimum 2).

The review-journal and authority/witness Pin types remain distinct. A conversion is made only at the explicit witness acknowledgement/quorum boundary.

## Reconciliation
1. Reconstruct and verify the root-authority-signed reviewer registry.
2. Require exact equality with the supplied registry Pin.
3. Reconstruct the multi-reviewer receipt journal using historical key validity and the same registry Pin.
4. Require exact equality with the supplied review-journal Pin.
5. Reconstruct and verify the witness acknowledgement chain against exact registry-history prefixes.
6. Require exact equality with the supplied witness-log Pin.
7. Require the requested number of distinct enrolled witness keys to attest the exact review-journal Pin.

On success, the report records all three ledger matches and quorum success.

## No overclaim
- `all_three_ledgers_reconciled` may be true after successful checks.
- `cross_session_recovery_verified` remains false: the verifier re-reads the supplied directories in the current execution and does not independently prove a separate machine/session or an off-host retained copy.
- `finality_verified` remains false: caller-supplied pin values and distinct public keys do not prove independent physical custody, independent operators, legal authority, or irreversible external finality.
- Distinct keys do not establish distinct people or organizations.
- No settlement, entitlement or legal decision is performed.

## Recovery
`recover_review_journal` invokes the existing bounded SPARK-004 recovery method and requires the current externally retained registry Pin. It does not mutate or repair the reviewer registry or witness log.

## Tests implemented
Four Rust tests cover successful three-ledger reconstruction and two-key witness quorum, stale/substituted pins for all three stores, quorum below two and wrong root authority, and review recovery requiring the current registry Pin. The independent static test is `tests/spark-finality.mjs`.

Native Cargo and full repository CI must pass before R3 is qualified. External witness/retainer storage and cross-host recovery remain future gates.
