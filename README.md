# Quantulate-X QOpt

QOpt is the proof-aware circuit optimization component of Quantulate-X.

**Status:** Initial proposal-only Rust implementation. It validates QCI input, scans adjacent single-qubit gate pairs, and emits deterministic candidates from the pinned QProof v1 rule catalog. It never mutates or replaces the input circuit.

The QProof revision pinned in `src/lib.rs` passed a real Lean build and axiom-audit CI ([run 47460865442](https://github.com/quantulate-x/qproof/actions/runs/47460865442)). The audit checked 161 declarations under the QProof module prefix and found only the allowlisted `propext`, `Classical.choice`, and `Quot.sound` dependencies. Candidates therefore report local proof status as `Verified`. N-qubit QCI circuit-context proof remains unavailable; QOpt does not apply candidates.

## Scope

- QCI 1.0 validation before scanning.
- Pauli involutions, S/Sdg inverse in both orders, S²=Z, and H²=I.
- Strict adjacency, same target, no controls, no parameters.
- Deterministic SHA-256 candidate fingerprints over the full ordered QCI circuit and catalog/rule identity.
- Source operation indices and optional IDs preserved.
- Separate local proof and circuit-context proof status.
- Structured rejections for missing/stale/incompatible proof metadata.
- Only the built-in pinned QProof catalog is trusted; caller-supplied catalogs remain Unverified even when their names and theorem-reference strings match.

No commutation, gate reordering, barriers/measurement/reset crossing, global-phase rewrite, e-graph, runtime prediction, or circuit mutation.

See the platform specification:
https://github.com/quantulate-x/docs/blob/main/specifications/qopt.md

Accepted architecture decision:
https://github.com/quantulate-x/docs/blob/main/decisions/0005-qopt-proof-gating.md
