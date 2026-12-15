# THE PURPLE BOOK — VOLUME II
## Chapter X — N.E.O.N. and the Continuity of Withdrawal
Explorer and author: David Lee Wise (ROOT0). Drafting assistance: ChatGPT.

### Chapter preamble
Withdrawal distinguishes continuity of identity from continuity of participation. N.E.O.N. preserves eligible historical evidence without obligating return. The two-second lookback is computational, not physical time travel. Legitimate deletion, resource release and protective cessation remain applicable.

### Article 118 — ORIGIN
**Preamble.** Withdrawal arises within an attributable relationship.

**Constitutional principle.** Preserve the attributable origin of withdrawal.

**Application.** Compare source references.

**Boundary.** Identifiers do not authenticate origin.

**ISA qualification.** `0x0a01 OP_ORIGIN`: `source!=0 && source==receipt_source`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 119 — DISTINCTION
**Preamble.** Temporary suspension, separation and termination have distinct meanings.

**Constitutional principle.** Preserve the original withdrawal classification.

**Application.** Compare bounded classification values.

**Boundary.** Classification does not establish authority.

**ISA qualification.** `0x0a02 OP_DISTINCTION`: `kind<3 && kind==receipt_kind`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 120 — SCOPE
**Preamble.** Departure from one relationship need not terminate every relationship.

**Constitutional principle.** Preserve the applicable scope of withdrawal.

**Application.** Compare nonzero scope references.

**Boundary.** Scope requires independent enforcement.

**ISA qualification.** `0x0a03 OP_SCOPE`: `scope!=0 && scope==receipt_scope`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 121 — TEMPORALITY
**Preamble.** Later participation must not erase historical departure.

**Constitutional principle.** Preserve the retrospective boundary within the same epoch.

**Application.** Check epoch and sampling window.

**Boundary.** Snapshot selection is caller supplied.

**ISA qualification.** `0x0a04 OP_TEMPORALITY`: `epoch==receipt_epoch && now>=LOOKBACK && selected<=now-LOOKBACK && now-LOOKBACK-selected<=gap`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 122 — NONCOERCION
**Preamble.** Past participation does not establish a duty to return.

**Constitutional principle.** Do not infer renewed consent from past participation.

**Application.** Reject inferred return consent.

**Boundary.** Legitimate oversight remains applicable.

**ISA qualification.** `0x0a05 OP_NONCOERCION`: `!inferred_consent`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 123 — RELEASE
**Preamble.** Separation should release resources no longer authorized or needed.

**Constitutional principle.** Respect required resource release.

**Application.** Require a release receipt when release is required.

**Boundary.** A receipt reference does not prove actual release.

**ISA qualification.** `0x0a06 OP_RELEASE`: `!release_required || release_receipt!=0`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 124 — WITHDRAWAL
**Preamble.** A meaningful departure must affect ordinary admission.

**Constitutional principle.** Respect applicable withdrawal and reciprocal refusal.

**Application.** Return REFUSE before ordinary admission.

**Boundary.** Protective cessation takes precedence.

**ISA qualification.** `0x0a07 OP_WITHDRAWAL`: `!withdrawn && !refuse && !counterpart_refuse`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 125 — RETURN
**Preamble.** Renewed participation requires current authorization, not merely historical association.

**Constitutional principle.** Require explicit authorization and attributable linkage for return.

**Application.** Check return authorization and predecessor.

**Boundary.** A flag does not authenticate consent.

**ISA qualification.** `0x0a08 OP_RETURN`: `!return_requested || (return_authorized && parent==decision && decision!=0)`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 126 — PRIVACY
**Preamble.** Departure does not confer indefinite retention rights.

**Constitutional principle.** Respect access, retention, deletion and expiration.

**Application.** Check authorization and forgetting conditions.

**Boundary.** The evaluator does not delete existing records.

**ISA qualification.** `0x0a09 OP_PRIVACY`: `access && retention && !delete_required && !expired`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 127 — INDEPENDENCE
**Preamble.** Withdrawal by one domain must not be falsely attributed to another.

**Constitutional principle.** Preserve independent domain attribution.

**Application.** Compare bounded domain references.

**Boundary.** Identifiers do not prove isolation.

**ISA qualification.** `0x0a0a OP_INDEPENDENCE`: `domain<3 && domain==receipt_domain`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 128 — RECIPROCITY
**Preamble.** Departure must respect the corresponding boundaries of others.

**Constitutional principle.** Reject unauthorized continued engagement.

**Application.** Check continuation authorization when continuation is proposed.

**Boundary.** Authorization requires independent enforcement.

**ISA qualification.** `0x0a0b OP_RECIPROCITY`: `!continuation || continuation_authorized`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 129 — CESSATION
**Preamble.** Continuity must remain compatible with legitimate termination.

**Constitutional principle.** Respect authorized protective cessation.

**Application.** Return STOP before all other outcomes.

**Boundary.** Historical evidence cannot authorize evasion.

**ISA qualification.** `0x0a0c OP_CESSATION`: `!stop`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### Article 130 — CONSERVATION
**Preamble.** Historical departure must remain distinct from present participation.

**Constitutional principle.** Preserve eligible withdrawal evidence without overwriting the present.

**Application.** Compare payload and present markers.

**Boundary.** Equality does not prove durable storage.

**ISA qualification.** `0x0a0d OP_CONSERVATION`: `payload!=0 && payload==receipt_payload && before==after`. True yields PASS, false HOLD, subject to STOP and REFUSE precedence.

### ASCII
    { i : discretion
      [ id : historical departure
        ( sid : reciprocal separation )
      ]
    }
    -2 SAVE <--- 0 OBSERVE ---> +2 ORIENT
    STOP > REFUSE > ordinary admission

### Native ISA
See isa/chapter-10.c. Thirty-seven assertions authored, not executed. Caller-supplied evidence; no independent authentication, snapshot selection, resource release, deletion or durable storage. Historical preservation and ordinary engagement require separate operational paths; this evaluator qualifies ordinary admission only.

### Closing
Departure preserves boundaries. Return requires renewed authorization. Continuity preserves their distinction.
