# THE PURPLE BOOK — VOLUME II
## Chapter V — N.E.O.N. and the Continuity of Inquiry
Explorer and author: David Lee Wise (ROOT0). Drafting assistance: ChatGPT.

### Chapter preamble
Inquiry establishes a relationship between intellect and the unknown. Without inquiry, continuity risks becoming repetition; without continuity, inquiry risks losing the origins of discovery. N.E.O.N. preserves historical questions and their evidence without inserting later knowledge into the past. Its positron-inspired lookback is computational, not physical time travel.

### Article 53 — ORIGIN
**Preamble.** Every inquiry begins within a particular historical context. Later understanding must not erase the circumstances that gave rise to the original question.

**Constitutional principle.** Preserve the attributable origin of inquiry.

**Application.** Retain the question's source identifier in its historical receipt.

**Boundary.** An identifier alone does not authenticate its source.

**ISA qualification.** `0x0501 OP_ORIGIN`: `source!=0 && source==receipt_source`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 54 — CURIOSITY
**Preamble.** Discovery requires room to examine what is not yet understood. Curiosity need not guarantee a useful conclusion.

**Constitutional principle.** Preserve authorized inquiry without requiring predetermined conclusions.

**Application.** Retain the original question reference.

**Boundary.** Curiosity does not override legitimate access boundaries.

**ISA qualification.** `0x0502 OP_CURIOSITY`: `question!=0 && question==receipt_question`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 55 — DISTINCTION
**Preamble.** Questions, hypotheses and observations occupy different epistemic roles. Confusing them converts possibility into apparent fact.

**Constitutional principle.** Distinguish inquiry from established evidence.

**Application.** Preserve the original epistemic classification.

**Boundary.** A classification is not proof of truth.

**ISA qualification.** `0x0503 OP_DISTINCTION`: `kind<3 && kind==receipt_kind`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 56 — EVIDENCE
**Preamble.** A conclusion is only as accountable as its supporting observations. Historical evidence must remain distinguishable from later interpretation.

**Constitutional principle.** Preserve attributable evidence without fabrication.

**Application.** Compare the retained evidence reference with the proposed receipt.

**Boundary.** Matching references do not independently authenticate evidence.

**ISA qualification.** `0x0504 OP_EVIDENCE`: `observed && evidence==receipt_evidence`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 57 — RETROSPECTION
**Preamble.** Later discoveries can alter the interpretation of an earlier question. They must not be inserted into its original historical state.

**Constitutional principle.** Respect the negative two-second historical boundary.

**Application.** Check the selected observation against the target and sampling tolerance.

**Boundary.** The caller supplies the selected observation; completeness is not proven.

**ISA qualification.** `0x0505 OP_RETROSPECTION`: `now>=LOOKBACK && selected<=now-LOOKBACK && now-LOOKBACK-selected<=gap`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 58 — UNCERTAINTY
**Preamble.** An unresolved question is a legitimate outcome of inquiry. Invented certainty damages the historical record.

**Constitutional principle.** Preserve unresolved inquiry without fabricated conclusions.

**Application.** Reject unsupported certainty in the proposed record.

**Boundary.** Uncertainty does not establish that all explanations are equally plausible.

**ISA qualification.** `0x0506 OP_UNCERTAINTY`: `!unsupported_certainty`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 59 — REFINEMENT
**Preamble.** A question may evolve as evidence accumulates. Its earlier form remains useful for understanding that evolution.

**Constitutional principle.** Retain the predecessor of a revised inquiry.

**Application.** Check the revision link against the historical question reference.

**Boundary.** A matching link does not establish the validity of the revision.

**ISA qualification.** `0x0507 OP_REFINEMENT`: `!revised || parent==question`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 60 — PLURALITY
**Preamble.** Independent inquiries can produce different interpretations of shared evidence. Agreement is not a prerequisite for preserving their histories.

**Constitutional principle.** Preserve independent domain attribution.

**Application.** Compare the historical domain with the receipt domain.

**Boundary.** Plurality does not excuse fabricated evidence.

**ISA qualification.** `0x0508 OP_PLURALITY`: `domain<3 && domain==receipt_domain`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 61 — DISCRETION
**Preamble.** Inquiry can be suspended without requiring a conclusion. Participation must not be inferred from the existence of a question.

**Constitutional principle.** Respect applicable refusal and discretion.

**Application.** Return REFUSE when refusal is established.

**Boundary.** Authorized protective cessation takes precedence.

**ISA qualification.** `0x0509 OP_DISCRETION`: `!refuse`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 62 — BOUNDARY
**Preamble.** The desire to discover does not confer unrestricted access. Inquiry remains accountable to privacy and legitimate authority.

**Constitutional principle.** Respect authorized access and retention scope.

**Application.** Require both access and retention authorization.

**Boundary.** Caller-supplied permissions require independent enforcement.

**ISA qualification.** `0x050a OP_BOUNDARY`: `access && retention`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 63 — RECIPROCITY
**Preamble.** Knowledge shared between domains must preserve its attribution. Reception does not transfer ownership or authority.

**Constitutional principle.** Preserve the source of received inquiry evidence.

**Application.** Require the received source reference to match its receipt.

**Boundary.** Attribution does not itself establish permission to redistribute.

**ISA qualification.** `0x050b OP_RECIPROCITY`: `received_source==receipt_received_source`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 64 — CESSATION
**Preamble.** An inquiry may encounter a legitimate boundary requiring suspension. Continuity must remain compatible with protective cessation.

**Constitutional principle.** Respect authorized protective cessation.

**Application.** Return STOP before evaluating admission predicates.

**Boundary.** Historical preservation does not authorize circumvention.

**ISA qualification.** `0x050c OP_CESSATION`: `!stop`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 65 — CONSERVATION
**Preamble.** Discovery changes understanding without requiring the destruction of its earlier record. The present must remain distinct from the preserved past.

**Constitutional principle.** Preserve historical inquiry without overwriting the present.

**Application.** Compare historical payload references and present-state markers.

**Boundary.** Reference equality does not prove durable storage or absence of side effects.

**ISA qualification.** `0x050d OP_CONSERVATION`: `payload==receipt_payload && before==after`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### ASCII
    { i : question
      [ id : historical evidence
        ( sid : independent interpretation )
      ]
    }
    -2 SAVE <--- 0 OBSERVE ---> +2 ORIENT

### Native ISA
See isa/chapter-05.c. Thirty assertions authored, not executed. Caller-supplied evidence; no independent authentication, snapshot selection or durable storage.

### Closing
Inquiry illuminates possibility. Evidence bounds understanding. Continuity preserves the origin of discovery.
