# Quantulate-X QOpt

QOpt is the proof-aware circuit optimization component of Quantulate-X.

**Status:** Proposal-only Rust candidate generation with arbitrary-width single-qubit circuit-context proof integration. QOpt validates QCI input, scans adjacent single-qubit gate pairs on the same target, and emits deterministic candidates from the pinned QProof v1 rule catalog. It never mutates or replaces the input circuit.

QOpt pins QProof source revision `4ba76c541d496013ee300d9bf8eec05db351dbc7`. That revision passed a real Lean build (6,378 Lake jobs) and an explicit axiom audit of 289 declarations in [QProof CI run 47476612215](https://github.com/quantulate-x/qproof/actions/runs/47476612215), allowing only `propext`, `Classical.choice`, and `Quot.sound`.

Candidates report local proof status as `Verified` for the built-in catalog. Circuit-context proof status is `Verified` when the entire circuit has any positive number of qubits, no classical bits or feature declarations, and consists solely of uncontrolled, parameter-free I/X/Y/Z/H/S/Sdg gates, each targeting exactly one qubit (which may differ between operations). This supports arbitrary-width registers and interleaved single-qubit gates, but not multi-qubit gates, controls, parameters, measurement, reset, or barriers. Unsupported contexts are `Unavailable`; copied theorem strings in caller-supplied catalogs remain `Unverified`. QOpt remains proposal-only and does not apply candidates. The arbitrary-width integration, including a two-qubit circuit with interleaved single-qubit operations and negative tests for controlled and multi-qubit gates, passes formatting, Clippy with warnings denied, and all 7 tests in [QOpt CI run 47476975039](https://github.com/quantulate-x/qopt/actions/runs/47476975039).

## Scope

- QCI 1.0 validation before scanning.
- Pauli involutions, S/Sdg inverse in both orders, S²=Z, and H²=I.
- Strict adjacency, same target, no controls, no parameters.
- Separate local and QCI circuit-context theorem references in each candidate.
- Deterministic SHA-256 candidate fingerprints (format version 2) over the full ordered QCI circuit and catalog/rule/context-theorem identity.
- Source operation indices and optional IDs preserved.
- Separate local proof and circuit-context proof status.
- Structured rejections for missing/stale/incompatible proof metadata.
- Only the built-in pinned QProof catalog is trusted; caller-supplied catalogs remain Unverified even when their names and theorem-reference strings match.

No commutation, gate reordering, barriers/measurement/reset crossing, global-phase rewrite, e-graph, runtime prediction, or circuit mutation.

See the platform specification:
https://github.com/quantulate-x/docs/blob/main/specifications/qopt.md

Accepted architecture decision:
https://github.com/quantulate-x/docs/blob/main/decisions/0005-qopt-proof-gating.md
