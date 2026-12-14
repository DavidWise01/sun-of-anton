# SPARK-002 qualification boundary

## Purpose
Provide a typed bridge between the SPARK browser interface and Anton's Rust observation/proposal modules while keeping the two channels distinct.

## Native typed interface
- `SystemObservation` is a copied, read-only view of the retained UEP-HEG-045R20 summary and the nine-sector utility register.
- `ProposalRequest::CommonPool` accepts already-reconciled utility receipts and the existing human authorization record.
- `ProposalRequest::EqualDividend` accepts pseudonymous eligibility attestations, pool/reserve values and the existing human authorization record.
- `prepare_proposal` returns a typed `ProposalDraft`; no settlement method exists.
- Observation and proposal structures explicitly carry the non-settlement boundary.

## Browser adapter boundary
The browser page renders a static mirror of the R20 snapshot and creates a typed JSON request draft. It does not call Rust, WASM, a remote inference API or an external account. The UI cannot authenticate an approver or verify an audited receipt bundle. A browser-local PASS is only a request-shape check; native `prepare_proposal` must validate real typed receipts before a proposal can be considered.

## Source-derived UEP limitations
The retained R20 report covers 21,504 of 65,536 deliberately selected synthetic histories (32.8125%), 32,256 parity checks and 1,032,192 represented policy-periods. It is not a representative population or national forecast. The aggregate report contains six policy summaries and an overall five-gate subset PASS/HOLD status; the individual threshold definitions and per-gate booleans are not available in the retained summary. SPARK must not invent them, promote a policy or modify historical data.

## Human governance
Human institutions retain responsibility for eligibility law, appropriations, public utility oversight, privacy, appeals, audit, due process and actual settlement. Network topology, employment, provider, political affiliation or participation in the model cannot determine an individual's eligibility.

## Tests added to the root qualification workflow
- `tests/spark_bridge.mjs`: static contract checks for typed observations, separate proposals and the browser boundary.
- `tests/spark-ui.mjs`: Playwright checks for the six-policy snapshot, human approval HOLD, request-only proposal, reserve rejection and the six-step tour.
- `cargo test --all-targets`: includes the Rust bridge unit tests when the workflow reaches the native suite.

## Pages inventory
The Pages packaging step now copies and exact-compares root-level HTML and JSON files, and explicitly requires the SPARK, UBI and SPORE chambers in the artifact. Live deployment remains dependent on the full qualification workflow succeeding.
