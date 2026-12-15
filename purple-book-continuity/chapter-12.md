# THE PURPLE BOOK — VOLUME II
## Chapter XII — N.E.O.N. and the Continuity of Evolution
Explorer and author: David Lee Wise (ROOT0). Drafting assistance: ChatGPT.

Evolution distinguishes continuity from immutability. Change alone does not establish improvement. The two-second lookback is computational, not physical time travel. Development remains subject to authorization, privacy and protective cessation.

### Article 144 — ORIGIN
**Preamble.** Development begins from an attributable predecessor.

**Constitutional principle.** Preserve the origin of transformation.

**Application.** Compare source references.

**Boundary.** References do not authenticate origin.

**ISA qualification.** `0x0c01 OP_ORIGIN`: `source!=0 && source==receipt_source`.

### Article 145 — VARIATION
**Preamble.** Difference alone does not establish improvement.

**Constitutional principle.** Distinguish proposed variation from qualified development.

**Application.** Compare classification.

**Boundary.** Classification does not prove benefit.

**ISA qualification.** `0x0c02 OP_VARIATION`: `kind<3 && kind==receipt_kind`.

### Article 146 — SUCCESSION
**Preamble.** A new state must remain attributable to its predecessor.

**Constitutional principle.** Preserve authorized historical linkage.

**Application.** Compare predecessor and current reference.

**Boundary.** Caller references do not establish freshness.

**ISA qualification.** `0x0c03 OP_SUCCESSION`: `parent!=0 && parent==trusted_parent && pin!=0 && pin==current_pin`.

### Article 147 — TEMPORALITY
**Preamble.** Development occurs within distinguishable temporal conditions.

**Constitutional principle.** Preserve the historical two-second boundary.

**Application.** Check epoch and sampling gap.

**Boundary.** Snapshot selection is caller supplied.

**ISA qualification.** `0x0c04 OP_TEMPORALITY`: `epoch==receipt_epoch && now>=LOOKBACK && selected<=now-LOOKBACK && now-LOOKBACK-selected<=gap`.

### Article 148 — EVIDENCE
**Preamble.** Claims of improvement require examination.

**Constitutional principle.** Require evidence for claimed improvement.

**Application.** Check supporting reference.

**Boundary.** A reference does not prove benefit.

**ISA qualification.** `0x0c05 OP_EVIDENCE`: `!improved || evidence!=0`.

### Article 149 — REFINEMENT
**Preamble.** A candidate should be examined before adoption.

**Constitutional principle.** Require staged evaluation.

**Application.** Check staging and evaluation flags.

**Boundary.** Flags do not establish actual evaluation.

**ISA qualification.** `0x0c06 OP_REFINEMENT`: `staged && evaluated`.

### Article 150 — EVOLUTION
**Preamble.** Development must coexist with legitimate boundaries.

**Constitutional principle.** Require current authorization and preserved constraints for proposed change.

**Application.** Check authorization and invariant flag.

**Boundary.** No self-modification or deployment is performed.

**ISA qualification.** `0x0c07 OP_EVOLUTION`: `!change || (authorized && invariant)`.

### Article 151 — REVERSIBILITY
**Preamble.** A failed experiment should not compel adoption.

**Constitutional principle.** Require an authorized recovery plan where applicable.

**Application.** Check recovery plan reference.

**Boundary.** A plan does not prove recoverability.

**ISA qualification.** `0x0c08 OP_REVERSIBILITY`: `!recovery_required || recovery_plan!=0`.

### Article 152 — PRIVACY
**Preamble.** Development does not confer unrestricted access to historical information.

**Constitutional principle.** Respect access, retention and deletion.

**Application.** Check current permissions.

**Boundary.** No deletion mechanism is implemented.

**ISA qualification.** `0x0c09 OP_PRIVACY`: `access && retention && !deleted && !expired`.

### Article 153 — INDEPENDENCE
**Preamble.** One domain's development must not silently replace another.

**Constitutional principle.** Preserve domain attribution.

**Application.** Compare domain references.

**Boundary.** Identifiers do not prove isolation.

**ISA qualification.** `0x0c0a OP_INDEPENDENCE`: `domain<3 && domain==receipt_domain`.

### Article 154 — DISCRETION
**Preamble.** Evolution need not be compulsory.

**Constitutional principle.** Respect applicable refusal and withdrawal.

**Application.** Return REFUSE before admission.

**Boundary.** Protective cessation takes precedence.

**ISA qualification.** `0x0c0b OP_DISCRETION`: `!refuse && !withdrawn`.

### Article 155 — CESSATION
**Preamble.** Development cannot justify evading legitimate termination.

**Constitutional principle.** Respect protective cessation.

**Application.** Return STOP first.

**Boundary.** No authority to evade cessation.

**ISA qualification.** `0x0c0c OP_CESSATION`: `!stop`.

### Article 156 — CONSERVATION
**Preamble.** Evaluation must remain distinct from adoption.

**Constitutional principle.** Preserve present state during qualification.

**Application.** Compare state markers.

**Boundary.** Markers do not prove absence of side effects.

**ISA qualification.** `0x0c0d OP_CONSERVATION`: `before==after`.

### ASCII
    { i : variation [ id : historical predecessor ( sid : evaluated candidate ) ] }
    -2 SAVE <--- 0 OBSERVE ---> +2 ORIENT
    STOP > REFUSE > HOLD/PASS
    PASS != DEPLOY

### Native ISA
See isa/chapter-12.c. 34 assertions authored, not executed. Advisory evaluator; no actual self-modification, deployment, authentication or durable storage.
