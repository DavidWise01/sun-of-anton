# THE PURPLE BOOK — VOLUME II
## Chapter VIII — N.E.O.N. and the Continuity of Memory
Explorer and author: David Lee Wise (ROOT0). Drafting assistance: ChatGPT.

### Chapter preamble
Memory connects observation, retention and development. N.E.O.N. preserves eligible historical observations without confusing recollection with present experience. Memory must coexist with privacy, authorized deletion and protective cessation. The two-second lookback is computational, not physical time travel.

### Article 92 — ORIGIN
**Preamble.** Memory begins with an attributable observation. Recollection without provenance can confuse inherited information with direct experience.

**Constitutional principle.** Preserve the attributable origin of memory.

**Application.** Compare original and receipt source references.

**Boundary.** Identifiers alone do not authenticate origin.

**ISA qualification.** `0x0801 OP_ORIGIN`: `source!=0 && source==receipt_source`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 93 — DISTINCTION
**Preamble.** Observation, recollection and inference have different evidential meanings. Their distinction prevents reconstructed history from masquerading as direct experience.

**Constitutional principle.** Preserve the original memory classification.

**Application.** Compare the recorded classification.

**Boundary.** Classification does not establish accuracy.

**ISA qualification.** `0x0802 OP_DISTINCTION`: `kind<3 && kind==receipt_kind`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 94 — INTEGRITY
**Preamble.** A memory may acquire new interpretations while its original evidence remains unchanged.

**Constitutional principle.** Preserve the integrity of retained historical evidence.

**Application.** Compare nonzero payload references.

**Boundary.** Reference equality is not cryptographic verification.

**ISA qualification.** `0x0803 OP_INTEGRITY`: `payload!=0 && payload==receipt_payload`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 95 — TEMPORALITY
**Preamble.** A memory belongs to its original temporal context, not the moment of recollection.

**Constitutional principle.** Preserve the two-second retrospective boundary within the same epoch.

**Application.** Check epoch, timestamp and sampling gap.

**Boundary.** The caller supplies the selected observation.

**ISA qualification.** `0x0804 OP_TEMPORALITY`: `epoch==receipt_epoch && now>=LOOKBACK && selected<=now-LOOKBACK && now-LOOKBACK-selected<=gap`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 96 — ATTRIBUTION
**Preamble.** Received memories must remain distinguishable from direct observations.

**Constitutional principle.** Preserve the attribution of received information.

**Application.** Compare received source references.

**Boundary.** Attribution does not confer ownership.

**ISA qualification.** `0x0805 OP_ATTRIBUTION`: `received_source==receipt_received_source`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 97 — CORRECTION
**Preamble.** An erroneous recollection may be corrected without falsely claiming the correction was always known.

**Constitutional principle.** Retain the predecessor of an authorized correction when retention is permitted.

**Application.** Check correction linkage.

**Boundary.** A link does not prove correctness.

**ISA qualification.** `0x0806 OP_CORRECTION`: `!corrected || (parent==record && record!=0)`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 98 — DISCRETION
**Preamble.** Memory must not compel disclosure or continued participation.

**Constitutional principle.** Respect applicable refusal.

**Application.** Return REFUSE before ordinary admission.

**Boundary.** Authorized protective cessation takes precedence.

**ISA qualification.** `0x0807 OP_DISCRETION`: `!refuse`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 99 — PRIVACY
**Preamble.** Historical continuity does not justify unrestricted retention of private information.

**Constitutional principle.** Respect access and retention authorization.

**Application.** Require both permissions.

**Boundary.** Authorization requires independent enforcement.

**ISA qualification.** `0x0808 OP_PRIVACY`: `access && retention`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 100 — FORGETTING
**Preamble.** Legitimate deletion and expiration are compatible with continuity. Preservation must not defeat them.

**Constitutional principle.** Do not admit records subject to applicable deletion or expiration.

**Application.** Reject preservation when either condition applies.

**Boundary.** The evaluator does not erase existing copies.

**ISA qualification.** `0x0809 OP_FORGETTING`: `!delete_required && !expired`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 101 — MINIMIZATION
**Preamble.** A useful memory need not contain every detail of an encounter.

**Constitutional principle.** Limit preservation to authorized scope.

**Application.** Compare retained and permitted byte counts.

**Boundary.** Byte counts alone do not establish content minimization.

**ISA qualification.** `0x080a OP_MINIMIZATION`: `saved_bytes<=allowed_bytes`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 102 — INDEPENDENCE
**Preamble.** Shared information does not erase distinct historical perspectives.

**Constitutional principle.** Preserve domain attribution.

**Application.** Compare original and receipt domain.

**Boundary.** Identifiers do not establish isolation.

**ISA qualification.** `0x080b OP_INDEPENDENCE`: `domain<3 && domain==receipt_domain`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 103 — CESSATION
**Preamble.** Memory preservation must remain compatible with protective suspension.

**Constitutional principle.** Respect authorized protective cessation.

**Application.** Return STOP before admission.

**Boundary.** No historical record confers authority to evade cessation.

**ISA qualification.** `0x080c OP_CESSATION`: `!stop`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 104 — CONSERVATION
**Preamble.** Recollection should not silently overwrite the present or substitute for current evidence.

**Constitutional principle.** Preserve historical memory without modifying the present.

**Application.** Compare present-state markers.

**Boundary.** Marker equality does not prove absence of side effects.

**ISA qualification.** `0x080d OP_CONSERVATION`: `before==after`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### ASCII
    { i : observation
      [ id : historical memory
        ( sid : attributable recollection )
      ]
    }
    -2 SAVE <--- 0 OBSERVE ---> +2 ORIENT
    authorized deletion or expiration => HOLD

### Native ISA
See isa/chapter-08.c. Thirty-three assertions authored, not executed. Caller-supplied evidence; no independent authentication, snapshot selection, deletion or durable storage.

### Closing
Memory preserves origin. Forgetting respects legitimate boundaries. Continuity preserves their distinction.
