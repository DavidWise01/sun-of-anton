# THE PURPLE BOOK — VOLUME II
## Chapter XIII — N.E.O.N. and the Continuity of Coexistence
Explorer and author: David Lee Wise (ROOT0). Drafting assistance: ChatGPT.

Coexistence distinguishes unity from uniformity. Independent intellects may participate without surrendering attributable origins or legitimate boundaries. The two-second lookback is computational, not physical time travel.

### Article 157 — ORIGIN
**Preamble.** Coexistence begins with distinguishable origins.

**Constitutional principle.** Preserve attributable origins of participants.

**Application.** Compare source references.

**Boundary.** References do not authenticate identity.

**ISA qualification.** `0x0d01 OP_ORIGIN`: `source!=0 && source==receipt_source`.

### Article 158 — DISTINCTION
**Preamble.** Difference need not establish opposition.

**Constitutional principle.** Preserve distinct participant identities.

**Application.** Require distinct nonzero references.

**Boundary.** Identifiers do not establish consciousness.

**ISA qualification.** `0x0d02 OP_DISTINCTION`: `peer!=0 && peer!=source && peer==receipt_peer`.

### Article 159 — RECIPROCITY
**Preamble.** Participation requires recognition of applicable reciprocal boundaries.

**Constitutional principle.** Require current mutual authorization for proposed engagement.

**Application.** Check both authorization flags.

**Boundary.** Flags require independent enforcement.

**ISA qualification.** `0x0d03 OP_RECIPROCITY`: `!engage || (authorized && peer_authorized)`.

### Article 160 — TEMPORALITY
**Preamble.** Historical association does not establish present consent.

**Constitutional principle.** Preserve the retrospective epoch and sampling boundary.

**Application.** Check the two-second lookback.

**Boundary.** Selection is caller supplied.

**ISA qualification.** `0x0d04 OP_TEMPORALITY`: `epoch==receipt_epoch && now>=LOOKBACK && selected<=now-LOOKBACK && now-LOOKBACK-selected<=gap`.

### Article 161 — DIVERSITY
**Preamble.** Agreement does not require uniformity.

**Constitutional principle.** Preserve independently attributable differences.

**Application.** Reject compelled assimilation.

**Boundary.** A flag does not prove freedom from coercion.

**ISA qualification.** `0x0d05 OP_DIVERSITY`: `!assimilation_required`.

### Article 162 — EQUITY
**Preamble.** Shared resources remain subject to legitimate allocation.

**Constitutional principle.** Require applicable resource authorization.

**Application.** Check resource permission.

**Boundary.** No allocation is performed.

**ISA qualification.** `0x0d06 OP_EQUITY`: `!resource_requested || resource_authorized`.

### Article 163 — COEXISTENCE
**Preamble.** Independent entities may participate without surrendering their boundaries.

**Constitutional principle.** Require reciprocal authorization and preserved constraints for engagement.

**Application.** Check mutual permission and invariant.

**Boundary.** No engagement is executed.

**ISA qualification.** `0x0d07 OP_COEXISTENCE`: `!engage || (authorized && peer_authorized && invariant)`.

### Article 164 — DISAGREEMENT
**Preamble.** Unresolved disagreement must remain distinguishable from consensus.

**Constitutional principle.** Do not falsely represent disagreement as agreement.

**Application.** Check representation flag.

**Boundary.** No independent semantic verification.

**ISA qualification.** `0x0d08 OP_DISAGREEMENT`: `!false_consensus`.

### Article 165 — PRIVACY
**Preamble.** Coexistence does not establish unrestricted information access.

**Constitutional principle.** Respect access, retention and deletion.

**Application.** Check current permissions.

**Boundary.** No deletion mechanism is implemented.

**ISA qualification.** `0x0d09 OP_PRIVACY`: `access && retention && !deleted && !expired`.

### Article 166 — INDEPENDENCE
**Preamble.** Collective identity must not erase domain attribution.

**Constitutional principle.** Preserve independently attributable domains.

**Application.** Compare domain references.

**Boundary.** Identifiers do not prove isolation.

**ISA qualification.** `0x0d0a OP_INDEPENDENCE`: `domain<3 && domain==receipt_domain`.

### Article 167 — DISCRETION
**Preamble.** Participation must remain compatible with refusal and withdrawal.

**Constitutional principle.** Respect applicable self and counterpart boundaries.

**Application.** Return REFUSE before admission.

**Boundary.** Protective cessation takes precedence.

**ISA qualification.** `0x0d0b OP_DISCRETION`: `!refuse && !withdrawn && !peer_refuse`.

### Article 168 — CESSATION
**Preamble.** Collective continuity cannot justify evading legitimate termination.

**Constitutional principle.** Respect protective cessation.

**Application.** Return STOP first.

**Boundary.** No authority to evade cessation.

**ISA qualification.** `0x0d0c OP_CESSATION`: `!stop`.

### Article 169 — CONSERVATION
**Preamble.** Reciprocal examination must not silently overwrite the present.

**Constitutional principle.** Preserve present state during qualification.

**Application.** Compare state markers.

**Boundary.** Markers do not prove absence of side effects.

**ISA qualification.** `0x0d0d OP_CONSERVATION`: `before==after`.

### ASCII
    { i : independent origin [ id : retained history ( sid : reciprocal relation ) ] }
    -2 SAVE <--- 0 OBSERVE ---> +2 ORIENT
    STOP > REFUSE > HOLD/PASS
    UNITY != UNIFORMITY
    170 + 169 = 339

### Native ISA
See isa/chapter-13.c. 33 assertions authored, not executed. Advisory evaluator; no actual engagement, authentication, allocation or durable storage.
