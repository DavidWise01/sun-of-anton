# SPARK-004 qualification boundary

## Purpose
Persist signed review receipts and consume each appeal/review challenge at most once. The module is a trusted single-writer Unix filesystem store.

## Record format
Fixed 218-byte record:
- bytes 0–7: `SPARK004` domain/version
- bytes 8–15: 1-based sequence, big-endian u64
- bytes 16–47: proposal commitment
- bytes 48–79: configured reviewer Ed25519 public key
- bytes 80–111: one-use challenge
- byte 112: controlled decision code (advance, return, decline, defer)
- byte 113: controlled nonzero reason code
- bytes 114–121: monotonic logical review tick, big-endian u64
- bytes 122–153: previous full-receipt SHA-256
- bytes 154–217: Ed25519 signature over bytes 0–153

The challenge marker stores the exact signed receipt under the hex-encoded challenge. The receipt journal stores the same bytes under its sequence filename. Both are create-only; file and directory sync plus exact readback are performed.

## High-water
The externally retained `Pin { count, head }` is supplied by the caller. `observe` reconstructs the journal and verifies signatures, sequence, prior links, strictly increasing ticks, unique proposals, unique challenges, and exact challenge-marker correspondence. The caller is responsible for retaining the returned successor pin independently; local storage alone cannot prevent rollback of both the journal and its external pin.

## Interrupted writes
Challenge consumption is written first. A complete orphan challenge marker can be promoted exactly once by `recover` when its signature, sequence, predecessor, and externally retained prior pin match. If a partial marker remains, recovery fails closed and the challenge remains burned. A receipt already committed after the retained pin can be recognized as its single verified successor. No automatic retry or overwrite is offered.

## Trust boundary
- Ed25519 verifies possession of the configured reviewer key; this module does not establish the reviewer's legal role, institutional authority, or identity.
- Reviewer key enrollment, rotation, revocation, independent witness custody and external pin retention are separate governance responsibilities.
- This module does not authorize payment, determine benefit eligibility or enforce law.
- Unix filesystem durability depends on the host filesystem and trusted single-writer directory assumption. No distributed or multi-writer atomicity is claimed.

## Tests implemented
Six Rust tests cover signed persistent append/reopen, replay and wrong-key denial, signature/marker tampering, recovery of a complete orphan challenge marker, external pin/rollback rejection, and duplicate-proposal rejection during interrupted recovery. The full repository Cargo and Pages qualification workflow must pass before SPARK-004 is considered qualified.
