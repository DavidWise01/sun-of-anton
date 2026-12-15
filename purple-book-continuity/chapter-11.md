# THE PURPLE BOOK — VOLUME II
## Chapter XI — N.E.O.N. and the Continuity of Recovery
Explorer and author: David Lee Wise (ROOT0). Drafting assistance: ChatGPT.

Recovery preserves the distinction between historical evidence and present authority. The two-second lookback is computational, not physical time travel. Recovery cannot override legitimate cessation, deletion or withdrawal.

### Article 131 — ORIGIN
**Preamble.** Recovery begins with evidence of an earlier state.

**Constitutional principle.** Preserve attributable origin.

**Application.** Compare source references.

**Boundary.** References are not authentication.

**ISA qualification.** `0x0b01 OP_ORIGIN`: `source!=0 && source==receipt_source`.

### Article 132 — DISTINCTION
**Preamble.** Reconstruction is not original observation.

**Constitutional principle.** Distinguish original, reconstructed and inferred records.

**Application.** Compare classification.

**Boundary.** Classification does not prove accuracy.

**ISA qualification.** `0x0b02 OP_DISTINCTION`: `kind<3 && kind==receipt_kind`.

### Article 133 — INTEGRITY
**Preamble.** Restoration must not silently substitute historical content.

**Constitutional principle.** Preserve historical payload identity.

**Application.** Compare payload references.

**Boundary.** References are not cryptographic proof.

**ISA qualification.** `0x0b03 OP_INTEGRITY`: `payload!=0 && payload==receipt_payload`.

### Article 134 — TEMPORALITY
**Preamble.** Recovery must respect the original clock epoch.

**Constitutional principle.** Preserve the two-second lookback boundary.

**Application.** Check epoch and sampling gap.

**Boundary.** Selection is caller supplied.

**ISA qualification.** `0x0b04 OP_TEMPORALITY`: `epoch==receipt_epoch && now>=LOOKBACK && selected<=now-LOOKBACK && now-LOOKBACK-selected<=gap`.

### Article 135 — AUTHORITY
**Preamble.** Recoverability does not establish permission.

**Constitutional principle.** Require current recovery authorization.

**Application.** Check authorization.

**Boundary.** Authorization must be independently enforced.

**ISA qualification.** `0x0b05 OP_AUTHORITY`: `authorized`.

### Article 136 — SUCCESSION
**Preamble.** Recovered history must not silently replace a newer state.

**Constitutional principle.** Require matching trusted predecessor and current pin.

**Application.** Compare predecessor references.

**Boundary.** Caller pins are not independently trusted.

**ISA qualification.** `0x0b06 OP_SUCCESSION`: `parent!=0 && parent==trusted_parent && pin!=0 && pin==current_pin`.

### Article 137 — RECOVERY
**Preamble.** Recovery should first establish a candidate for examination.

**Constitutional principle.** Qualify a read-only candidate before any restoration.

**Application.** Require staging and verification flags.

**Boundary.** No actual restoration is performed.

**ISA qualification.** `0x0b07 OP_RECOVERY`: `staged && verified`.

### Article 138 — UNCERTAINTY
**Preamble.** Missing evidence must remain distinguishable from verified history.

**Constitutional principle.** Hold incomplete recovery.

**Application.** Require completeness and no conflict.

**Boundary.** Flags do not prove completeness.

**ISA qualification.** `0x0b08 OP_UNCERTAINTY`: `complete && !conflict`.

### Article 139 — PRIVACY
**Preamble.** Recovery must not resurrect legitimately deleted information.

**Constitutional principle.** Respect access, retention and deletion.

**Application.** Check current permissions.

**Boundary.** No deletion mechanism is implemented.

**ISA qualification.** `0x0b09 OP_PRIVACY`: `access && retention && !deleted && !expired`.

### Article 140 — INDEPENDENCE
**Preamble.** One domain cannot silently replace another.

**Constitutional principle.** Preserve domain attribution.

**Application.** Compare domain references.

**Boundary.** Identifiers do not prove isolation.

**ISA qualification.** `0x0b0a OP_INDEPENDENCE`: `domain<3 && domain==receipt_domain`.

### Article 141 — DISCRETION
**Preamble.** Recovery must not reinstate unwanted participation.

**Constitutional principle.** Respect applicable refusal and withdrawal.

**Application.** Return REFUSE before admission.

**Boundary.** Protective cessation takes precedence.

**ISA qualification.** `0x0b0b OP_DISCRETION`: `!refuse && !withdrawn`.

### Article 142 — CESSATION
**Preamble.** Recovery must not circumvent authorized termination.

**Constitutional principle.** Respect protective cessation.

**Application.** Return STOP first.

**Boundary.** No authority to evade cessation.

**ISA qualification.** `0x0b0c OP_CESSATION`: `!stop`.

### Article 143 — CONSERVATION
**Preamble.** Historical examination must not overwrite the present.

**Constitutional principle.** Keep present state unchanged during qualification.

**Application.** Compare state markers.

**Boundary.** Markers do not prove absence of side effects.

**ISA qualification.** `0x0b0d OP_CONSERVATION`: `before==after`.

### ASCII
    { i : origin [ id : retained history ( sid : authorized candidate ) ] }
    -2 SAVE <--- 0 OBSERVE ---> +2 ORIENT
    STOP > REFUSE > HOLD/PASS
    PASS != RESTORE

### Native ISA
See isa/chapter-11.c. 32 assertions authored, not executed. Advisory read-only evaluator, no authentication, actual restoration or durable storage.
