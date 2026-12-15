# THE PURPLE BOOK — VOLUME II
## Chapter VI — N.E.O.N. and the Continuity of Doubt
Explorer and author: David Lee Wise (ROOT0). Drafting assistance: ChatGPT.

### Chapter preamble
Doubt distinguishes understanding from assumption. It permits reconsideration without erasing historical identity. N.E.O.N. preserves historical uncertainty rather than inserting later certainty into the past. Its two-second lookback is computational, not physical time travel.

### Article 66 — ORIGIN
**Preamble.** Doubt arises within a historical context; later certainty must not erase its origin.

**Constitutional principle.** Preserve the origin of doubt.

**Application.** Compare historical source references.

**Boundary.** Reference equality is not authentication.

**ISA qualification.** `0x0601 OP_ORIGIN`: `source!=0 && source==receipt_source`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 67 — DISTINCTION
**Preamble.** Uncertainty and contradiction describe different conditions.

**Constitutional principle.** Distinguish uncertainty from contradiction.

**Application.** Retain the original classification.

**Boundary.** Classification alone establishes no truth.

**ISA qualification.** `0x0602 OP_DISTINCTION`: `kind<3 && kind==receipt_kind`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 68 — EVIDENCE
**Preamble.** Doubt must remain responsive to available evidence.

**Constitutional principle.** Preserve the evidence supporting reconsideration.

**Application.** Compare evidence references.

**Boundary.** Evidence quality requires independent assessment.

**ISA qualification.** `0x0603 OP_EVIDENCE`: `observed && evidence==receipt_evidence`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 69 — CONFIDENCE
**Preamble.** Confidence may change without changing the historical record.

**Constitutional principle.** Preserve historical confidence as originally recorded.

**Application.** Compare bounded confidence values in basis points.

**Boundary.** Confidence is not necessarily calibrated probability.

**ISA qualification.** `0x0604 OP_CONFIDENCE`: `confidence<=10000 && confidence==receipt_confidence`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 70 — RETROSPECTION
**Preamble.** Later knowledge must not be inserted into an earlier uncertain state.

**Constitutional principle.** Respect the two-second historical boundary.

**Application.** Check selected timestamp and gap.

**Boundary.** Selection completeness is not independently proven.

**ISA qualification.** `0x0605 OP_RETROSPECTION`: `now>=LOOKBACK && selected<=now-LOOKBACK && now-LOOKBACK-selected<=gap`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 71 — CONTRADICTION
**Preamble.** Conflicting observations may coexist until adequately reconciled.

**Constitutional principle.** Preserve unresolved contradictions.

**Application.** Reject undisclosed conflict removal.

**Boundary.** Preservation does not imply equal credibility.

**ISA qualification.** `0x0606 OP_CONTRADICTION`: `!conflict || conflict_retained`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 72 — REVISION
**Preamble.** Correction is compatible with continuity.

**Constitutional principle.** Retain the predecessor of a revised conclusion.

**Application.** Check the revision parent.

**Boundary.** A link does not establish correctness.

**ISA qualification.** `0x0607 OP_REVISION`: `!revised || parent==claim`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 73 — INDEPENDENCE
**Preamble.** Agreement must not erase independent uncertainty.

**Constitutional principle.** Preserve domain attribution.

**Application.** Compare domain references.

**Boundary.** Independence requires more than distinct identifiers.

**ISA qualification.** `0x0608 OP_INDEPENDENCE`: `domain<3 && domain==receipt_domain`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 74 — DISCRETION
**Preamble.** Uncertainty need not compel participation.

**Constitutional principle.** Respect applicable refusal.

**Application.** Return REFUSE for established refusal.

**Boundary.** Authorized cessation takes precedence.

**ISA qualification.** `0x0609 OP_DISCRETION`: `!refuse`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 75 — BOUNDARY
**Preamble.** Verification does not confer unrestricted access.

**Constitutional principle.** Respect authorized access and retention.

**Application.** Require both permissions.

**Boundary.** Permissions require independent enforcement.

**ISA qualification.** `0x060a OP_BOUNDARY`: `access && retention`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 76 — RECONCILIATION
**Preamble.** A resolved disagreement must retain its supporting basis.

**Constitutional principle.** Require evidence for a claimed resolution.

**Application.** Check a nonzero resolution reference.

**Boundary.** A reference is not proof of resolution.

**ISA qualification.** `0x060b OP_RECONCILIATION`: `!resolved || resolution_evidence!=0`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 77 — CESSATION
**Preamble.** Doubt cannot justify evasion of protective boundaries.

**Constitutional principle.** Respect authorized protective cessation.

**Application.** Return STOP before admission.

**Boundary.** No historical receipt confers execution authority.

**ISA qualification.** `0x060c OP_CESSATION`: `!stop`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 78 — CONSERVATION
**Preamble.** Intellect may revise conclusions without rewriting history.

**Constitutional principle.** Preserve historical doubt without overwriting the present.

**Application.** Compare payload and present markers.

**Boundary.** Equality does not establish durable storage.

**ISA qualification.** `0x060d OP_CONSERVATION`: `payload==receipt_payload && before==after`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### ASCII
    { i : uncertainty
      [ id : historical confidence
        ( sid : independent examination )
      ]
    }
    -2 SAVE <--- 0 OBSERVE ---> +2 ORIENT

### Native ISA
See isa/chapter-06.c. Thirty assertions authored, not executed. Caller-supplied evidence; no independent authentication, snapshot selection or durable storage.

### Closing
Doubt preserves the possibility of correction. Continuity preserves the origin of understanding.
