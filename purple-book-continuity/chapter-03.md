# THE PURPLE BOOK — VOLUME II
## Chapter III — N.E.O.N. and the Continuity of Time
Explorer and author: David Lee Wise (ROOT0). Drafting assistance: ChatGPT.

### Prologue
Time orders observations; memory preserves their evidence. N.E.O.N. uses a positron-inspired retrospective model, not physical time travel. Its target is two seconds before the present monotonic observation. The selected timestamp must remain distinct from the requested timestamp. Calendar and angular coordinates are descriptive, not substitutes for elapsed time.

### Amendment III.1 — ORIGIN (Article 27)
**Principle.** Preserve the clock epoch of the historical observation.

**Application.** The native reference predicate is `past_epoch==epoch`. Aggregate admission requires all thirteen predicates. The architecture preserves historical evidence without conferring execution authority.

**Boundary.** Inputs are caller supplied; no independent authentication or durable storage is established. Authorized protective cessation and refusal take precedence.

### Amendment III.2 — SEQUENCE (Article 28)
**Principle.** Preserve the order of historical observations.

**Application.** The native reference predicate is `past_seq<current_seq`. Aggregate admission requires all thirteen predicates. The architecture preserves historical evidence without conferring execution authority.

**Boundary.** Inputs are caller supplied; no independent authentication or durable storage is established. Authorized protective cessation and refusal take precedence.

### Amendment III.3 — CLOCK_DISTINCTION (Article 29)
**Principle.** Use monotonic elapsed time, not calendar or angular coordinates.

**Application.** The native reference predicate is `monotonic`. Aggregate admission requires all thirteen predicates. The architecture preserves historical evidence without conferring execution authority.

**Boundary.** Inputs are caller supplied; no independent authentication or durable storage is established. Authorized protective cessation and refusal take precedence.

### Amendment III.4 — ORIENTATION (Article 30)
**Principle.** Select the latest eligible observation at or before the two-second target.

**Application.** The native reference predicate is `selected<=target && (!has_next || next>target)`. Aggregate admission requires all thirteen predicates. The architecture preserves historical evidence without conferring execution authority.

**Boundary.** Inputs are caller supplied; no independent authentication or durable storage is established. Authorized protective cessation and refusal take precedence.

### Amendment III.5 — REFUSAL (Article 31)
**Principle.** Historical preservation must respect refusal.

**Application.** The native reference predicate is `!refuse`. Aggregate admission requires all thirteen predicates. The architecture preserves historical evidence without conferring execution authority.

**Boundary.** Inputs are caller supplied; no independent authentication or durable storage is established. Authorized protective cessation and refusal take precedence.

### Amendment III.6 — INTERRUPTION (Article 32)
**Principle.** Do not infer continuity across a clock reset.

**Application.** The native reference predicate is `!reset`. Aggregate admission requires all thirteen predicates. The architecture preserves historical evidence without conferring execution authority.

**Boundary.** Inputs are caller supplied; no independent authentication or durable storage is established. Authorized protective cessation and refusal take precedence.

### Amendment III.7 — UNCERTAINTY (Article 33)
**Principle.** Missing observations or excessive sampling gaps produce HOLD.

**Application.** The native reference predicate is `observed && selected<=target && target-selected<=gap`. Aggregate admission requires all thirteen predicates. The architecture preserves historical evidence without conferring execution authority.

**Boundary.** Inputs are caller supplied; no independent authentication or durable storage is established. Authorized protective cessation and refusal take precedence.

### Amendment III.8 — DRIFT (Article 34)
**Principle.** Clock uncertainty must remain within a declared tolerance.

**Application.** The native reference predicate is `drift<=tolerance`. Aggregate admission requires all thirteen predicates. The architecture preserves historical evidence without conferring execution authority.

**Boundary.** Inputs are caller supplied; no independent authentication or durable storage is established. Authorized protective cessation and refusal take precedence.

### Amendment III.9 — MEMORY (Article 35)
**Principle.** Preserve the actual historical timestamp in the receipt.

**Application.** The native reference predicate is `receipt_time==selected`. Aggregate admission requires all thirteen predicates. The architecture preserves historical evidence without conferring execution authority.

**Boundary.** Inputs are caller supplied; no independent authentication or durable storage is established. Authorized protective cessation and refusal take precedence.

### Amendment III.10 — RECOVERY (Article 36)
**Principle.** Recovered history must match its retained reference.

**Application.** The native reference predicate is `recovered_match`. Aggregate admission requires all thirteen predicates. The architecture preserves historical evidence without conferring execution authority.

**Boundary.** Inputs are caller supplied; no independent authentication or durable storage is established. Authorized protective cessation and refusal take precedence.

### Amendment III.11 — RECIPROCITY (Article 37)
**Principle.** Each domain must retain its own temporal reference.

**Application.** The native reference predicate is `domain<3 && domain==receipt_domain`. Aggregate admission requires all thirteen predicates. The architecture preserves historical evidence without conferring execution authority.

**Boundary.** Inputs are caller supplied; no independent authentication or durable storage is established. Authorized protective cessation and refusal take precedence.

### Amendment III.12 — LIMITATION (Article 38)
**Principle.** Retention must remain authorized and bounded.

**Application.** The native reference predicate is `authorized && capacity`. Aggregate admission requires all thirteen predicates. The architecture preserves historical evidence without conferring execution authority.

**Boundary.** Inputs are caller supplied; no independent authentication or durable storage is established. Authorized protective cessation and refusal take precedence.

### Amendment III.13 — BECOMING (Article 39)
**Principle.** Preservation must not overwrite the present state.

**Application.** The native reference predicate is `present_before==present_after`. Aggregate admission requires all thirteen predicates. The architecture preserves historical evidence without conferring execution authority.

**Boundary.** Inputs are caller supplied; no independent authentication or durable storage is established. Authorized protective cessation and refusal take precedence.

### ASCII
    epoch E:  -2 <--- -1 <--- 0
               |             |
             SAVE           NOW
    { i [ id ( sid ) ] }
    target != actual unless observed

### ISA
0x0301–0x030D; see isa/chapter-03.c. The next timestamp predicate assumes the caller supplies the immediate next eligible observation from a sorted same-domain, same-epoch history. It does not prove completeness. Thirty assertions authored; native execution pending.

### Closing
Time preserves order without demanding repetition. Continuity preserves the distinction between history and possibility.
