# Quantulate-X QOpt

QOpt is the proof-aware circuit optimization component of Quantulate-X.

**Status:** Proposal-only Rust candidate generation with arbitrary-width single-qubit and controlled-single-qubit circuit-context proof integration. QOpt validates QCI input, scans adjacent supported gate pairs on the same target, and emits deterministic candidates from the pinned QProof v1 rule catalog. It never mutates or replaces the input circuit.

QOpt consumes the shared `quantulate-x-qproof-catalog` Rust crate from QProof source revision `7b513c301898746619b79efb2e2cab9d83ce680c`. The crate is the canonical source for stable rule IDs, versions, ordered gate patterns, replacements, theorem references, and preconditions; QOpt does not maintain a duplicate rule table. That revision passed a real Lean build of 6,378 Lake jobs and the explicit axiom-audit policy in [QProof CI run 47478814844](https://github.com/quantulate-x/qproof/actions/runs/47478814844). The six controlled-context rule theorems were added to the audit; only `propext`, `Classical.choice`, and `Quot.sound` are allowed.

Candidates report local proof status as `Verified` for the built-in catalog. Circuit-context proof status is `Verified` when the entire circuit has a positive number of qubits, no classical bits or feature declarations, and consists solely of parameter-free I/X/Y/Z/H/S/Sdg gates, each with exactly one target qubit. Gates may be controlled or uncontrolled. If any operation in the circuit has controls, QOpt uses the corresponding controlled-context theorem reference; otherwise it uses the uncontrolled embedded-context theorem.

For a controlled candidate, the adjacent gates must have the same target and exactly identical ordered control predicates, including positive and negative controls. The replacement preserves that control list. QProof's theorem requires every control to be disjoint from its target; QCI validation checks this structural precondition before QOpt scans the circuit. The proof supports arbitrary supported controlled or uncontrolled operations in the surrounding context. Multi-qubit gates, parameters, measurement, reset, barriers, classical bits, and feature declarations remain outside the verified subset. Unsupported contexts are `Unavailable`; copied theorem strings in caller-supplied catalogs remain `Unverified`.

The controlled integration passes formatting, Clippy with warnings denied, and all 9 tests in [QOpt CI run 47480470951](https://github.com/quantulate-x/qopt/actions/runs/47480470951). QOpt remains proposal-only and does not apply candidates.

## Scope

- QCI 1.0 validation before scanning.
- Pauli involutions, S/Sdg inverse in both orders, S²=Z, and H²=I.
- Strict adjacency, same target, parameter-free gates, and identical control predicates for controlled pairs.
- Shared QProof catalog supplies stable IDs, ordered patterns, replacements, and local/uncontrolled/controlled theorem references.
- Deterministic SHA-256 candidate fingerprints (format version 3) over the full ordered QCI circuit and catalog/rule/theorem identity.
- Source operation indices and optional IDs preserved.
- Separate local proof and circuit-context proof status.
- Structured rejections for missing/stale/incompatible proof metadata.
- Only the built-in pinned QProof catalog is trusted; caller-supplied catalogs remain Unverified even when their names and theorem-reference strings match.

No commutation, gate reordering, barriers/measurement/reset crossing, global-phase rewrite, e-graph, runtime prediction, or circuit mutation.

See the platform specification:
https://github.com/quantulate-x/docs/blob/main/specifications/qopt.md

Accepted architecture decision:
https://github.com/quantulate-x/docs/blob/main/decisions/0005-qopt-proof-gating.md
