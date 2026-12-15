# SPARK-005R5 — Retainer interrupted-write recovery

## Recovery inputs
- Externally retained RetainerPin for the expected retainer-log prefix.
- Current externally retained reviewer-registry AuthorityPin.
- Root authority verifying key.
- Trusted single-writer Unix filesystem directory containing numbered retainer records and one-use challenge markers.

## Recovery behavior
1. Verify the current reviewer registry equals the supplied registry pin.
2. Reconstruct complete numbered retainer records, checking sequence, Ed25519 signatures, historical retainer enrollment, tick ordering, predecessor hashes, challenge uniqueness and retainer/pin-set uniqueness.
3. Verify every matching challenge marker is byte-identical to its numbered record.
4. Permit at most one complete signed orphan challenge marker.
5. Require the orphan sequence to be the exact next sequence, its predecessor to equal the retained retainer high-water, its tick to advance, and its retainer/pin identity not to duplicate earlier records.
6. Promote the orphan using create-only write, fsync, exact readback and directory sync.
7. Reconstruct and return the successor pin.

A previously committed one-record successor of the retained pin can be recognized and returned. No automatic retry, overwrite or challenge reuse is permitted.

## Fail-closed cases
- Partial challenge marker.
- Multiple orphan challenge markers.
- Orphan marker with invalid signature, unregistered/revoked historical key, stale registry prefix, wrong challenge filename, wrong sequence, wrong predecessor, nonadvancing tick or duplicate retainer/pin identity.
- More than one successor beyond retained high-water.
- Stale or substituted externally retained reviewer-registry pin.
- Unexpected directory entries or corrupt/competing numbered records.

## Tests
Retainer Rust tests include complete orphan recovery, reopening after recovery, partial-marker rejection, multiple-competing-orphan rejection and one already-committed successor. tests/spark-retainer.mjs asserts the recovery method and test cases. src/spark_finality.rs exposes recover_retainer_log under the four-ledger verifier.

## Boundary
This proves bounded recovery from the supplied local directory relative to externally retained pins. It does not establish cross-host recovery, independent physical custody, a distributed witness service or external finality. Those remain unverified.

## Quorum API hardening
The standalone retainer quorum verifier independently checks that its supplied reviewer-registry pin equals the current reconstructed registry head. A stale registry pin fails even if the caller does not first invoke the retainer observation API. The native regression suite covers this direct-call boundary.
