# Quantulate-X QOpt

QOpt is the proof-aware circuit optimization component of Quantulate-X.

**Status:** Architecture contract defined; implementation has not started.

QOpt owns optimization candidate generation, proof gating, provenance, and cost reasoning. It does not execute circuits, choose simulator backends, or shrink failing circuits.

The initial design is deliberately proposal-only. QProof v1 proves selected single-qubit matrix identities, but circuit-context lifting is a separate proof obligation. QOpt must not silently materialize a whole-circuit rewrite until that obligation is met.

See the platform specification:
https://github.com/quantulate-x/docs/blob/main/specifications/qopt.md

Accepted architecture decision:
https://github.com/quantulate-x/docs/blob/main/decisions/0005-qopt-proof-gating.md
