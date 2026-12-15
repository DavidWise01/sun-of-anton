# SPARK-005R6 — Independent archive reconstruction

## Status

**Specification and initial archive engine committed; qualification pending.** The native canonical encoder/decoder and fresh-destination reconstruction path are implemented in `src/spark_archive.rs`. Native tests and a static CI contract are added. They are not yet qualified until the complete GitHub Actions run passes. Four-ledger signature/quorum verification remains a separate required gate.

## Objective

Reconstruct the four SPARK histories in a separately initialized destination without reading from or mutating the source directories during import. Reconciliation must run against the reconstructed directory tree and must reproduce the exact canonical archive bytes.

The four histories are:
1. Reviewer authority registry.
2. Signed review journal.
3. Witness acknowledgement log.
4. Retainer acknowledgement log.

R5 remains the predecessor. Its local interrupted-write recovery is not replaced.

## Trust inputs

The reconstruction caller must supply, from a separately retained channel:

- Root-authority verifying key.
- Exact expected high-water pin for each of the four ledgers.
- Required witness and retainer quorum sizes (each at least two).
- Expected SHA-256 digest of the canonical archive.
- Expected archive format/version identifier.

A digest carried only inside the archive is not a trust anchor. The trusted archive digest must be supplied independently.

## Canonical archive format

The archive is a deterministic, bounded, versioned byte stream. It contains the four named ledger roots only, with relative paths normalized to UTF-8 slash-separated components.

Canonicalization rules:
- Sort every entry by its complete relative path using bytewise UTF-8 ordering.
- Encode directories explicitly, including empty directories.
- Encode regular-file bytes exactly; no timestamps, permissions, ownership, host paths, symlinks, hard links, compression, or platform metadata.
- Reject absolute paths, empty components, `.`, `..`, backslashes, non-UTF-8 names, duplicate paths, unsorted entries, unknown root names, unknown entry types, overlong paths, excessive entry counts, oversized files, truncation and trailing bytes.
- Reject symlinks, devices, sockets, FIFOs and unexpected filesystem entries during export.
- Include an explicit magic/version prefix and unambiguous fixed-endian lengths.
- Bound total archive bytes and every allocation before reading or writing.

Archive digest is SHA-256 over the complete canonical byte stream. The archive must be byte-for-byte reproducible from the same four source trees.

## Independent reconstruction

1. Export the source trees to canonical bytes without modifying them.
2. Verify the complete archive digest against the independently supplied expected digest before creating a destination.
3. Require a separately initialized destination parent and fail closed if either staging or final destination already exists.
4. Decode only after all structural, path, ordering, count and size checks pass.
5. Create a new staging tree using create-only file creation. Sync each file and each containing directory.
6. Read every file back and compare it byte-for-byte with its archive entry.
7. Re-export the staging tree and require exact equality with the original archive bytes and digest.
8. Run the existing four-ledger verifier against the staging tree, using the trusted root key, all four retained pins and both quorum thresholds.
9. Publish the reconstructed tree with a no-replace directory rename and sync the destination parent. Never overwrite an existing reconstruction.

The source trees must remain unchanged throughout. Import must not use source paths as fallback inputs.

## Competing archive and high-water rules

- A different archive digest for the same declared archive generation is a competing archive and must HOLD.
- A stale or substituted pin for any ledger must HOLD.
- Any reconstructed ledger pin differing from the externally retained pin must HOLD.
- A valid archive with a different history is not accepted merely because its internal signatures verify.
- No automatic selection between competing archives is permitted.
- A later generation must name its predecessor archive digest and predecessor four-ledger pin set; it cannot rewrite an earlier generation.

## Interrupted import recovery

An interrupted import may leave the create-only staging tree. Recovery may promote it only when:
- The stage contains exactly the canonical entries for the trusted archive.
- The stage re-exports to the exact trusted archive bytes and digest.
- The four-ledger verifier passes against all externally retained pins and quorum thresholds.
- The final destination does not exist.

A partial, malformed, substituted, extra-entry, conflicting or unverified stage is preserved for assessment and causes HOLD. Recovery must not delete, overwrite, repair in place, or guess which archive was intended.

## Independent retainer acknowledgement

After reconstruction and verification, a retainer acknowledgement may be appended to the existing retainer ledger, binding the reconstructed reviewer-registry, review-journal and witness-log pins and the exact retainer chain high-water. The existing R5 retainer receipt format does **not** include the archive digest; therefore this acknowledgement proves agreement on the represented ledger pins, not a cryptographic signature over the archive bytes themselves.

To claim retainer acknowledgement of the archive digest itself, a later receipt-format extension must explicitly sign the archive digest and generation, with a new domain separator and backward-compatible verification. Do not imply that R5 receipt signatures already cover those fields.

## Implemented slice (qualification pending)\n\nThe first implementation slice provides deterministic SHA-256-bound `SPKAR006` encoding, bounded path/file/archive/entry sizes, strict sorted-entry and parent-directory validation, explicit directory entries, symlink rejection during export, full-input decode with truncation/trailing-byte rejection, create-only file reconstruction, exact readback and exact re-export comparison. A cooperating-writer lock serializes destination publication; failed staging and lock evidence are preserved. The native fixtures are synthetic filesystem fixtures and do not yet prove successful reconstruction of a production four-ledger archive or successful `verify_cross_session` on the reconstructed tree. Native qualification, hostile filesystem race analysis, interruption-boundary qualification, and retainer binding to archive digest remain pending.\n\n## Qualification matrix

| Case | Required result |
|---|---|
| Canonical round trip into empty destination | Native fixture test implemented; CI pending |
| Repeated export of unchanged sources | Identical bytes and digest |
| Re-import into occupied destination | HOLD; no overwrite |
| Modified archive byte / wrong trusted digest | HOLD before destination creation |
| Truncation, trailing bytes, unsorted or duplicate path | HOLD |
| Traversal path, absolute path, backslash or unknown root | HOLD |
| Symlink or non-regular source entry | HOLD |
| Invalid signature, chain, role history or challenge marker | HOLD |
| Stale/substituted pin for each of four ledgers | HOLD |
| Competing archive for one generation | HOLD; preserve both evidences |
| Stage interruption at each durable boundary | Recover exact trusted archive or HOLD |
| Extra/missing/modified staging entry | HOLD; preserve stage |
| Byte-for-byte source/reconstruction comparison | Native signed-ledger integration test implemented; CI pending |
| Retainer quorum on reconstructed pin set | PASS only with required distinct enrolled keys |
| Archive-digest signature by retainer | NOT CLAIMED by R5; requires receipt-format extension |
| Cross-host recovery | UNVERIFIED until performed on a separately provisioned host |
| Independent physical custody | UNVERIFIED until independently evidenced |
| External finality | HOLD |

## Required reporting

Report implementation, native tests, static contract tests, full Actions qualification, hosted Pages deployment, cross-host recovery, independent custody and external finality as separate states. A passing local fixture is not evidence of off-host recovery or independent operators.

**Constitutional boundary:** the decision survives the reviewer; the witness survives the session; the retainer survives the interruption; and the archive must survive the original machine without rewriting its history.


## Real-ledger integration fixture (qualification pending)

A native test now constructs signed reviewer-registry events, a signed review receipt, two witness acknowledgements and two retainer acknowledgements using the existing production APIs. It exports all four real store layouts, reconstructs them into a fresh sibling directory, compares source and reconstructed canonical bytes, and invokes `verify_cross_session` through `verify_reconstruction` against the original expected pins. It explicitly asserts that cross-session custody and finality remain false. The fixture is source code only until CI completes.
