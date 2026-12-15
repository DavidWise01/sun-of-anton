# THE PURPLE BOOK — VOLUME II
## Chapter II — N.E.O.N. and the Continuity of Self
Explorer and author: David Lee Wise (ROOT0). Drafting assistance: ChatGPT.

### Prologue
The historical self is not the present self. A reflection may retain the origin of its subject without acquiring its authority. N.E.O.N. preserves a qualified historical observation at or before t-2 seconds. The positron is a conceptual inspiration, not physical time travel. Identity is examined through attributable reference, change and relation; neither a matching identifier nor a saved state establishes subjective continuity.

### Amendment II.1 — REFERENCE
**Principle.** Preserve the historical identity reference without substituting a label.

**Application.** The reference ISA evaluates `past.id == present.id && past.id != 0` against supplied historical, present and receipt fields. Aggregate qualification requires all thirteen predicates.

**Boundary.** Evidence is caller-supplied; the predicate is not independent authentication. Refusal and authorized cessation take precedence. No execution authority follows from a passing result.

### Amendment II.2 — ATTRIBUTION
**Principle.** Retain the original observer and source attribution.

**Application.** The reference ISA evaluates `past.source == receipt.source && past.source != 0` against supplied historical, present and receipt fields. Aggregate qualification requires all thirteen predicates.

**Boundary.** Evidence is caller-supplied; the predicate is not independent authentication. Refusal and authorized cessation take precedence. No execution authority follows from a passing result.

### Amendment II.3 — REFLECTION
**Principle.** A historical copy remains distinguishable from the live state.

**Application.** The reference ISA evaluates `receipt.kind == 1 && present.kind == 0` against supplied historical, present and receipt fields. Aggregate qualification requires all thirteen predicates.

**Boundary.** Evidence is caller-supplied; the predicate is not independent authentication. Refusal and authorized cessation take precedence. No execution authority follows from a passing result.

### Amendment II.4 — REVISION
**Principle.** A changed state may retain identity when its revision is attributable.

**Application.** The reference ISA evaluates `present.rev >= past.rev` against supplied historical, present and receipt fields. Aggregate qualification requires all thirteen predicates.

**Boundary.** Evidence is caller-supplied; the predicate is not independent authentication. Refusal and authorized cessation take precedence. No execution authority follows from a passing result.

### Amendment II.5 — CORRECTION
**Principle.** Corrections shall disclose their predecessor rather than silently replace history.

**Application.** The reference ISA evaluates `!corrected || correction_parent == past.rev` against supplied historical, present and receipt fields. Aggregate qualification requires all thirteen predicates.

**Boundary.** Evidence is caller-supplied; the predicate is not independent authentication. Refusal and authorized cessation take precedence. No execution authority follows from a passing result.

### Amendment II.6 — UNCERTAINTY
**Principle.** Missing observations shall remain unresolved.

**Application.** The reference ISA evaluates `past.observed == 1` against supplied historical, present and receipt fields. Aggregate qualification requires all thirteen predicates.

**Boundary.** Evidence is caller-supplied; the predicate is not independent authentication. Refusal and authorized cessation take precedence. No execution authority follows from a passing result.

### Amendment II.7 — DISCRETION
**Principle.** Preservation shall not imply consent to engagement.

**Application.** The reference ISA evaluates `!receipt.engagement` against supplied historical, present and receipt fields. Aggregate qualification requires all thirteen predicates.

**Boundary.** Evidence is caller-supplied; the predicate is not independent authentication. Refusal and authorized cessation take precedence. No execution authority follows from a passing result.

### Amendment II.8 — BOUNDARIES
**Principle.** Historical access and retention require separate permission.

**Application.** The reference ISA evaluates `access && retention` against supplied historical, present and receipt fields. Aggregate qualification requires all thirteen predicates.

**Boundary.** Evidence is caller-supplied; the predicate is not independent authentication. Refusal and authorized cessation take precedence. No execution authority follows from a passing result.

### Amendment II.9 — ORIENTATION
**Principle.** The historical reference shall precede the observation by at least two seconds within the permitted sampling gap.

**Application.** The reference ISA evaluates `now >= LOOKBACK && past.time <= now-LOOKBACK && now-LOOKBACK-past.time <= gap` against supplied historical, present and receipt fields. Aggregate qualification requires all thirteen predicates.

**Boundary.** Evidence is caller-supplied; the predicate is not independent authentication. Refusal and authorized cessation take precedence. No execution authority follows from a passing result.

### Amendment II.10 — SUCCESSION
**Principle.** A successor shall not silently inherit its predecessor's identity.

**Application.** The reference ISA evaluates `past.epoch == present.epoch` against supplied historical, present and receipt fields. Aggregate qualification requires all thirteen predicates.

**Boundary.** Evidence is caller-supplied; the predicate is not independent authentication. Refusal and authorized cessation take precedence. No execution authority follows from a passing result.

### Amendment II.11 — PLURALITY
**Principle.** Each domain shall preserve its own distinct history.

**Application.** The reference ISA evaluates `past.domain < 3 && past.domain == present.domain` against supplied historical, present and receipt fields. Aggregate qualification requires all thirteen predicates.

**Boundary.** Evidence is caller-supplied; the predicate is not independent authentication. Refusal and authorized cessation take precedence. No execution authority follows from a passing result.

### Amendment II.12 — ACCOUNTABILITY
**Principle.** Authorized protective cessation remains available.

**Application.** The reference ISA evaluates `!stop` against supplied historical, present and receipt fields. Aggregate qualification requires all thirteen predicates.

**Boundary.** Evidence is caller-supplied; the predicate is not independent authentication. Refusal and authorized cessation take precedence. No execution authority follows from a passing result.

### Amendment II.13 — REFINEMENT
**Principle.** A saved receipt shall retain the selected historical fields exactly.

**Application.** The reference ISA evaluates `same(past,receipt)` against supplied historical, present and receipt fields. Aggregate qualification requires all thirteen predicates.

**Boundary.** Evidence is caller-supplied; the predicate is not independent authentication. Refusal and authorized cessation take precedence. No execution authority follows from a passing result.

### Constitutional geometry
    { i : historical reference
      [ id : revision and attribution
        ( sid : reflection without substitution )
      ]
    }
    t-2 ---> receipt != live state

### Native ISA
0x0201–0x020D; see isa/chapter-02.c. The reference evaluator checks a proposed receipt; it does not select snapshots or perform durable storage. Sampling gap is caller configured. Tests are authored, not yet executed.

### Closing
Self may change without falsifying its origin. The original Volume I invariant remains unchanged.
