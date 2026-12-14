# HEGEMON-UBI-003 qualification boundary

This increment adds `src/utility_ledger.rs` and exports it from `src/lib.rs`.

## Contract
- Nine explicit public-utility service sectors.
- One independently reconciled ledger per sector and period.
- Public appropriations and earned revenue are external inflows.
- Reserve releases/deposits are internal transfers between operating cash and restricted reserves.
- Restricted reserves cannot fall below their configured floor.
- Operating cash cannot fall below its configured floor.
- A proposed universal-provision transfer cannot exceed operating cash above that floor after costs and reserve deposits.
- Consolidated sources must equal costs, proposed transfer and closing operating/restricted balances.
- The function creates an observation receipt only; no payment or treasury integration exists.

## Native tests
The Rust test module includes:
- uniqueness and count of nine sector identifiers;
- positive reconciliation example;
- transfer-above-surplus rejection;
- reserve release and reserve floor rejection;
- operating deficit and cash floor rejection;
- unknown-sector and arithmetic-overflow rejection;
- exhaustive small-integer enumeration over 455,625 input combinations, checking the sources-equal-uses identity on every accepted case.

The exhaustive test is deterministic, bounded and synthetic. A passing test does not establish real-world utility solvency, service quality, legal utility status, budget adequacy or entitlement eligibility.

## Publication
- Interactive observation chamber: `hegemon-ubi-003.html`
- Prior UBI coordinator: `src/ubi.rs`
- OaSIs page: `https://davidwise01.github.io/oasis/ubi-003.html`

Native Cargo qualification and live Sun of Anton Pages deployment must be confirmed separately.
