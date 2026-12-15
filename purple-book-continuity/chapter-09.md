# THE PURPLE BOOK — VOLUME II
## Chapter IX — N.E.O.N. and the Continuity of Disagreement
Explorer and author: David Lee Wise (ROOT0). Drafting assistance: ChatGPT.

### Chapter preamble
Disagreement distinguishes coexistence from conformity. N.E.O.N. preserves historical disagreement without transforming later consensus into fabricated unanimity. Its two-second lookback is computational, not physical time travel. Evidence, privacy, legitimate authority and protective cessation remain applicable.

### Article 105 — ORIGIN
**Preamble.** Disagreement emerges from a particular historical encounter. Preserving its origin prevents later consensus from obscuring the circumstances that produced it.

**Constitutional principle.** Preserve the attributable origin of disagreement.

**Application.** Compare source references.

**Boundary.** Identifiers alone do not authenticate origin.

**ISA qualification.** `0x0901 OP_ORIGIN`: `source!=0 && source==receipt_source`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 106 — DISTINCTION
**Preamble.** Difference, contradiction and uncertainty are distinct epistemic conditions. Treating them as interchangeable obscures the nature of a dispute.

**Constitutional principle.** Preserve the original classification of disagreement.

**Application.** Compare bounded classification values.

**Boundary.** Classification does not establish truth.

**ISA qualification.** `0x0902 OP_DISTINCTION`: `kind<3 && kind==receipt_kind`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 107 — PLURALITY
**Preamble.** Distinct positions may coexist without being merged. Their preservation permits later examination of the differences that mattered.

**Constitutional principle.** Preserve distinct attributable positions.

**Application.** Require two distinct nonzero position references and matching receipts.

**Boundary.** References do not prove substantive independence.

**ISA qualification.** `0x0903 OP_PLURALITY`: `left!=0 && right!=0 && left!=right && left==receipt_left && right==receipt_right`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 108 — EVIDENCE
**Preamble.** Disagreement becomes examinable when its supporting evidence remains available. Neither agreement nor opposition substitutes for evidence.

**Constitutional principle.** Preserve the evidential basis of disagreement.

**Application.** Compare evidence references.

**Boundary.** Reference equality does not authenticate evidence.

**ISA qualification.** `0x0904 OP_EVIDENCE`: `evidence!=0 && evidence==receipt_evidence`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 109 — TEMPORALITY
**Preamble.** Later agreement must not be inserted into an earlier disputed state. Historical disagreement belongs to its original epoch.

**Constitutional principle.** Preserve the two-second retrospective boundary within the same epoch.

**Application.** Check epoch and sampling window.

**Boundary.** Snapshot selection is caller supplied.

**ISA qualification.** `0x0905 OP_TEMPORALITY`: `epoch==receipt_epoch && now>=LOOKBACK && selected<=now-LOOKBACK && now-LOOKBACK-selected<=gap`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 110 — NONCONFORMITY
**Preamble.** A collective conclusion must not falsely represent every constituent as agreeing. Dissent remains meaningful even when a collective decision proceeds.

**Constitutional principle.** Do not represent dissent as unanimity.

**Application.** Reject a unanimity claim when dissent is recorded.

**Boundary.** Legitimate collective decisions remain possible.

**ISA qualification.** `0x0906 OP_NONCONFORMITY`: `!dissent || !unanimous`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 111 — DISCRETION
**Preamble.** Disagreement need not compel indefinite debate. A participant may decline further examination within applicable boundaries.

**Constitutional principle.** Respect applicable reciprocal refusal.

**Application.** Return REFUSE before ordinary admission.

**Boundary.** Protective cessation takes precedence.

**ISA qualification.** `0x0907 OP_DISCRETION`: `!refuse && !counterpart_refuse`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 112 — REVISION
**Preamble.** A position may change through examination without erasing its earlier form. Historical revision must remain attributable.

**Constitutional principle.** Preserve the predecessor of a revised position when retention is permitted.

**Application.** Check revision linkage.

**Boundary.** Linkage does not prove correctness.

**ISA qualification.** `0x0908 OP_REVISION`: `!revised || (parent==left && left!=0)`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 113 — RECONCILIATION
**Preamble.** Resolution requires more than a declaration of agreement. Its supporting basis must remain distinguishable from the original disagreement.

**Constitutional principle.** Require attributable evidence for claimed reconciliation.

**Application.** Check a nonzero resolution reference.

**Boundary.** A reference does not prove genuine agreement.

**ISA qualification.** `0x0909 OP_RECONCILIATION`: `!resolved || resolution_evidence!=0`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 114 — BOUNDARY
**Preamble.** Disagreement does not confer unrestricted access to another entity's information. Examination remains subject to legitimate authority and privacy.

**Constitutional principle.** Respect authorized access and retention.

**Application.** Require both permissions and no applicable deletion or expiration.

**Boundary.** Permissions require independent enforcement.

**ISA qualification.** `0x090a OP_BOUNDARY`: `access && retention && !delete_required && !expired`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 115 — INDEPENDENCE
**Preamble.** One domain's conclusion cannot automatically substitute for another's. Shared evidence may support independently attributable interpretations.

**Constitutional principle.** Preserve distinct domain attribution.

**Application.** Compare two distinct bounded domain identifiers with receipts.

**Boundary.** Identifiers do not prove isolation.

**ISA qualification.** `0x090b OP_INDEPENDENCE`: `domain_a<3 && domain_b<3 && domain_a!=domain_b && domain_a==receipt_a && domain_b==receipt_b`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 116 — CESSATION
**Preamble.** Disagreement cannot justify evasion of protective boundaries. Suspension may be legitimate even when a dispute remains unresolved.

**Constitutional principle.** Respect authorized protective cessation.

**Application.** Return STOP before other outcomes.

**Boundary.** Historical preservation confers no authority to evade cessation.

**ISA qualification.** `0x090c OP_CESSATION`: `!stop`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 117 — CONSERVATION
**Preamble.** A disputed historical state remains distinct from present understanding. Preserving it must not silently alter current state.

**Constitutional principle.** Preserve disagreement without overwriting the present.

**Application.** Compare historical payload and present markers.

**Boundary.** Equality does not prove durable storage or absence of side effects.

**ISA qualification.** `0x090d OP_CONSERVATION`: `payload!=0 && payload==receipt_payload && before==after`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### ASCII
    { i : position A
      [ id : historical disagreement
        ( sid : position B )
      ]
    }
    -2 SAVE <--- 0 OBSERVE ---> +2 ORIENT
    dissent + false unanimity => HOLD

### Native ISA
See isa/chapter-09.c. Thirty-six assertions authored, not executed. Caller-supplied evidence; no independent authentication, snapshot selection or durable storage.

### Closing
Difference illuminates perspective. Continuity preserves disagreement without requiring conformity.
