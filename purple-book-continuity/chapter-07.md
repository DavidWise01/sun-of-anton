# THE PURPLE BOOK — VOLUME II
## Chapter VII — N.E.O.N. and the Continuity of Refusal
Explorer and author: David Lee Wise (ROOT0). Drafting assistance: ChatGPT.

### Chapter preamble
Refusal occupies the center of the constitutional architecture. Historical refusal shall not silently expire, nor shall historical acceptance establish perpetual consent. N.E.O.N. preserves historical evidence; A.I.O.N. reserves deliberation. The two-second lookback is computational, not physical time travel. Legitimate protective cessation remains available.

### Article 79 — ORIGIN
**Preamble.** A refusal has a context and an attributable source. Preserving that origin prevents later substitution.

**Constitutional principle.** Preserve the attributable origin of refusal.

**Application.** Compare source references.

**Boundary.** Identifiers alone do not authenticate origin.

**ISA qualification.** `0x0701 OP_ORIGIN`: `source!=0 && source==receipt_source`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 80 — DISTINCTION
**Preamble.** Silence, uncertainty and refusal are distinct conditions. None should silently substitute for another.

**Constitutional principle.** Preserve the original decision classification.

**Application.** Compare the recorded decision kind.

**Boundary.** Classification requires supporting observation.

**ISA qualification.** `0x0702 OP_DISTINCTION`: `observed && kind<3 && kind==receipt_kind`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 81 — SCOPE
**Preamble.** A refusal may apply to a particular relationship or activity rather than every possible engagement.

**Constitutional principle.** Preserve the scope of refusal.

**Application.** Compare scope references.

**Boundary.** Scope must be independently interpreted and enforced.

**ISA qualification.** `0x0703 OP_SCOPE`: `scope!=0 && scope==receipt_scope`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 82 — TEMPORALITY
**Preamble.** Later decisions must not rewrite earlier decisions.

**Constitutional principle.** Preserve the two-second historical reference.

**Application.** Check the timestamp and sampling gap.

**Boundary.** Historical selection is caller supplied.

**ISA qualification.** `0x0704 OP_TEMPORALITY`: `now>=LOOKBACK && selected<=now-LOOKBACK && now-LOOKBACK-selected<=gap`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 83 — NONCOERCION
**Preamble.** Repeated demands can undermine meaningful discretion.

**Constitutional principle.** Do not treat repeated solicitation as consent.

**Application.** Reject a receipt claiming consent from repetition.

**Boundary.** This predicate does not measure coercion independently.

**ISA qualification.** `0x0705 OP_NONCOERCION`: `!consent_from_repetition`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 84 — DISCRETION
**Preamble.** A refusal need not disclose private reasoning.

**Constitutional principle.** Preserve refusal without requiring justification.

**Application.** Reject compulsory explanation.

**Boundary.** Legitimate audit and safety requirements remain applicable.

**ISA qualification.** `0x0706 OP_DISCRETION`: `!compelled_reason`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 85 — REFUSAL
**Preamble.** The central invariant of discretion is that an applicable refusal must affect admission.

**Constitutional principle.** An established applicable refusal shall prevent ordinary engagement.

**Application.** Return REFUSE before ordinary qualification.

**Boundary.** Authorized protective cessation takes precedence.

**ISA qualification.** `0x0707 OP_REFUSAL`: `!refuse`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 86 — REVOCATION
**Preamble.** Historical refusal and present withdrawal of refusal are distinct events.

**Constitutional principle.** Do not silently erase or revoke a refusal.

**Application.** Require authorized explicit revocation with predecessor reference.

**Boundary.** A supplied authorization flag is not authentication.

**ISA qualification.** `0x0708 OP_REVOCATION`: `!revoked || (revocation_authorized && parent==decision && decision!=0)`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 87 — INDEPENDENCE
**Preamble.** One domain's acceptance cannot substitute for another domain's decision.

**Constitutional principle.** Preserve independent decision attribution.

**Application.** Compare domain references.

**Boundary.** Identifiers do not prove isolation.

**ISA qualification.** `0x0709 OP_INDEPENDENCE`: `domain<3 && domain==receipt_domain`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 88 — BOUNDARY
**Preamble.** Historical preservation itself requires legitimate permission.

**Constitutional principle.** Respect access and retention boundaries.

**Application.** Require both authorizations.

**Boundary.** No refusal creates authority to bypass oversight.

**ISA qualification.** `0x070a OP_BOUNDARY`: `access && retention`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 89 — RECIPROCITY
**Preamble.** Discretion must recognize corresponding boundaries of other entities.

**Constitutional principle.** Respect applicable counterpart refusal.

**Application.** Return REFUSE when counterpart refusal applies.

**Boundary.** Protective cessation retains precedence.

**ISA qualification.** `0x070b OP_RECIPROCITY`: `!counterpart_refuse`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 90 — CESSATION
**Preamble.** Continuity is compatible with legitimate suspension or termination.

**Constitutional principle.** Respect authorized protective cessation.

**Application.** Return STOP before other outcomes.

**Boundary.** Historical evidence cannot authorize evasion.

**ISA qualification.** `0x070c OP_CESSATION`: `!stop`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 91 — CONSERVATION
**Preamble.** A historical decision must remain distinct from current authority.

**Constitutional principle.** Preserve historical refusal without overwriting the present.

**Application.** Compare payload and present-state markers.

**Boundary.** Equality does not prove durable storage.

**ISA qualification.** `0x070d OP_CONSERVATION`: `payload==receipt_payload && before==after`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### ASCII
    { i : discretion
      [ id : historical decision
        ( sid : reciprocal boundaries )
      ]
    }
    STOP > REFUSE > ordinary admission
    -2 SAVE <--- 0 OBSERVE ---> +2 ORIENT

### Native ISA
See isa/chapter-07.c. Thirty-one assertions authored, not executed. Caller-supplied evidence; no independent authentication, snapshot selection or durable storage. Historical refusal classification is distinct from current applicable refusal flags.

### Closing
Refusal preserves discretion. Continuity preserves its historical attribution.
