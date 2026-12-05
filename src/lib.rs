use quantulate_x_qci::{Circuit, Control, Gate, GateOperation, Operation, ParameterType};
use sha2::{Digest, Sha256};
use thiserror::Error;

/// The immutable QProof revision whose catalog is embedded by this QOpt build.
pub const QPROOF_CATALOG_REVISION: &str = "ce1af289b4bfa9ef4537e59691fa8df428a5715f";

/// Stable identifiers shared with QProof.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RuleId {
    PauliXInvolution,
    PauliYInvolution,
    PauliZInvolution,
    PhaseSAdjointInverse,
    PhaseSSquareZ,
    HadamardInvolution,
}

impl RuleId {
    pub const fn stable_name(self) -> &'static str {
        match self {
            Self::PauliXInvolution => "pauli.x.involution",
            Self::PauliYInvolution => "pauli.y.involution",
            Self::PauliZInvolution => "pauli.z.involution",
            Self::PhaseSAdjointInverse => "phase.s.adjoint-inverse",
            Self::PhaseSSquareZ => "phase.s.square-z",
            Self::HadamardInvolution => "hadamard.involution",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EquivalenceKind {
    ExactOperator,
    UpToGlobalPhase,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleDescriptor {
    pub id: RuleId,
    pub version: u32,
    pub equivalence: EquivalenceKind,
    pub theorem_ref: &'static str,
    pub circuit_context_theorem_ref: &'static str,
    pub controlled_circuit_context_theorem_ref: &'static str,
    pub precondition: &'static str,
}

/// An immutable snapshot of the proof catalog used for candidate generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofCatalog {
    revision: &'static str,
    rules: Vec<RuleDescriptor>,
    trusted: bool,
}

impl ProofCatalog {
    /// Returns the six exact-identity rules exported by the pinned QProof v1 catalog.
    pub fn qproof_v1() -> Self {
        Self {
            revision: QPROOF_CATALOG_REVISION,
            trusted: true,
            rules: vec![
                RuleDescriptor {
                    id: RuleId::PauliXInvolution,
                    version: 1,
                    equivalence: EquivalenceKind::ExactOperator,
                    theorem_ref: "QuantulateX.QProof.pauliXRule_sound",
                    circuit_context_theorem_ref: "QuantulateX.QProof.pauliXRule_qci_embedded_context",
                    controlled_circuit_context_theorem_ref: "QuantulateX.QProof.pauliXRule_qci_controlled_embedded_context",
                    precondition: "two adjacent X gates with identical controls on the same target",
                },
                RuleDescriptor {
                    id: RuleId::PauliYInvolution,
                    version: 1,
                    equivalence: EquivalenceKind::ExactOperator,
                    theorem_ref: "QuantulateX.QProof.pauliYRule_sound",
                    circuit_context_theorem_ref: "QuantulateX.QProof.pauliYRule_qci_embedded_context",
                    controlled_circuit_context_theorem_ref: "QuantulateX.QProof.pauliYRule_qci_controlled_embedded_context",
                    precondition: "two adjacent Y gates with identical controls on the same target",
                },
                RuleDescriptor {
                    id: RuleId::PauliZInvolution,
                    version: 1,
                    equivalence: EquivalenceKind::ExactOperator,
                    theorem_ref: "QuantulateX.QProof.pauliZRule_sound",
                    circuit_context_theorem_ref: "QuantulateX.QProof.pauliZRule_qci_embedded_context",
                    controlled_circuit_context_theorem_ref: "QuantulateX.QProof.pauliZRule_qci_controlled_embedded_context",
                    precondition: "two adjacent Z gates with identical controls on the same target",
                },
                RuleDescriptor {
                    id: RuleId::PhaseSAdjointInverse,
                    version: 1,
                    equivalence: EquivalenceKind::ExactOperator,
                    theorem_ref: "QuantulateX.QProof.phaseSAdjointInverseRule_sound",
                    circuit_context_theorem_ref:
                        "QuantulateX.QProof.phaseSAdjointInverseRule_qci_embedded_context_both_orders",
                    controlled_circuit_context_theorem_ref: "QuantulateX.QProof.phaseSAdjointInverseRule_qci_controlled_embedded_context_both_orders",
                    precondition: "adjacent S and Sdg gates in either order with identical controls on the same target",
                },
                RuleDescriptor {
                    id: RuleId::PhaseSSquareZ,
                    version: 1,
                    equivalence: EquivalenceKind::ExactOperator,
                    theorem_ref: "QuantulateX.QProof.phaseSSquareZRule_sound",
                    circuit_context_theorem_ref: "QuantulateX.QProof.phaseSSquareZRule_qci_embedded_context",
                    controlled_circuit_context_theorem_ref: "QuantulateX.QProof.phaseSSquareZRule_qci_controlled_embedded_context",
                    precondition: "two adjacent S gates with identical controls on the same target",
                },
                RuleDescriptor {
                    id: RuleId::HadamardInvolution,
                    version: 1,
                    equivalence: EquivalenceKind::ExactOperator,
                    theorem_ref: "QuantulateX.QProof.hadamardInvolutionRule_sound",
                    circuit_context_theorem_ref:
                        "QuantulateX.QProof.hadamardInvolutionRule_qci_embedded_context",
                    controlled_circuit_context_theorem_ref: "QuantulateX.QProof.hadamardInvolutionRule_qci_controlled_embedded_context",
                    precondition: "two adjacent H gates with identical controls on the same target",
                },
            ],
        }
    }

    /// Creates a catalog that is not trusted as proof evidence.
    ///
    /// Matching rule names and theorem-reference strings are insufficient to
    /// establish that a catalog was kernel-checked. Only the built-in pinned
    /// QProof catalog is marked trusted by this crate.
    pub fn from_untrusted(revision: &'static str, rules: Vec<RuleDescriptor>) -> Self {
        Self {
            revision,
            rules,
            trusted: false,
        }
    }

    pub fn revision(&self) -> &'static str {
        self.revision
    }

    pub fn rules(&self) -> &[RuleDescriptor] {
        &self.rules
    }

    fn find(&self, id: RuleId) -> Option<&RuleDescriptor> {
        self.rules.iter().find(|rule| rule.id == id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProofStatus {
    Verified,
    Unverified,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructuralDelta {
    pub operations_before: usize,
    pub operations_after: usize,
    pub operations_removed: usize,
}

/// A proposal only. QOpt v1 never applies this replacement to the input circuit.
#[derive(Debug, Clone, PartialEq)]
pub struct RewriteCandidate {
    pub fingerprint_version: u32,
    pub fingerprint: [u8; 32],
    pub rule_id: RuleId,
    pub rule_version: u32,
    pub theorem_ref: &'static str,
    pub circuit_context_theorem_ref: Option<&'static str>,
    pub proof_catalog_revision: &'static str,
    pub source_indices: [usize; 2],
    pub source_operation_ids: [Option<String>; 2],
    pub replacement: Vec<GateOperation>,
    pub local_proof_status: ProofStatus,
    pub circuit_context_proof_status: ProofStatus,
    pub structural_delta: StructuralDelta,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RejectionReason {
    MissingRule,
    RuleVersionMismatch { expected: u32, actual: u32 },
    MissingTheoremReference,
    NonExactEquivalence,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RejectedCandidate {
    pub source_indices: [usize; 2],
    pub rule_id: RuleId,
    pub reason: RejectionReason,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OptimizationResult {
    pub proof_catalog_revision: &'static str,
    pub candidates: Vec<RewriteCandidate>,
    pub rejected: Vec<RejectedCandidate>,
}

#[derive(Debug, Error)]
pub enum OptimizationError {
    #[error("invalid QCI circuit: {0}")]
    InvalidCircuit(String),
}

/// Scans adjacent QCI operations and returns proof-gated rewrite proposals.
///
/// The input circuit is validated and never mutated. Candidate generation is
/// deterministic and deliberately limited to the QProof v1 single-qubit rules.
pub fn generate_candidates(
    circuit: &Circuit,
    catalog: &ProofCatalog,
) -> Result<OptimizationResult, OptimizationError> {
    circuit
        .validate()
        .map_err(|error| OptimizationError::InvalidCircuit(error.to_string()))?;

    let mut result = OptimizationResult {
        proof_catalog_revision: catalog.revision,
        candidates: Vec::new(),
        rejected: Vec::new(),
    };

    for index in 0..circuit.operations.len().saturating_sub(1) {
        let Some((rule_id, target, replacement_gate, controls)) =
            recognize_pair(&circuit.operations[index], &circuit.operations[index + 1])
        else {
            continue;
        };

        let Some(descriptor) = catalog.find(rule_id) else {
            result.rejected.push(RejectedCandidate {
                source_indices: [index, index + 1],
                rule_id,
                reason: RejectionReason::MissingRule,
            });
            continue;
        };

        if descriptor.version != 1 {
            result.rejected.push(RejectedCandidate {
                source_indices: [index, index + 1],
                rule_id,
                reason: RejectionReason::RuleVersionMismatch {
                    expected: 1,
                    actual: descriptor.version,
                },
            });
            continue;
        }
        if descriptor.theorem_ref.is_empty() {
            result.rejected.push(RejectedCandidate {
                source_indices: [index, index + 1],
                rule_id,
                reason: RejectionReason::MissingTheoremReference,
            });
            continue;
        }
        if descriptor.equivalence != EquivalenceKind::ExactOperator {
            result.rejected.push(RejectedCandidate {
                source_indices: [index, index + 1],
                rule_id,
                reason: RejectionReason::NonExactEquivalence,
            });
            continue;
        }

        let source_operation_ids = [
            circuit.operations[index].op_id().map(str::to_owned),
            circuit.operations[index + 1].op_id().map(str::to_owned),
        ];
        let mut replacement_gate_operation = GateOperation::new(replacement_gate, vec![target]);
        replacement_gate_operation.controls = controls.clone();
        let replacement = vec![replacement_gate_operation];
        let use_controlled_context = circuit.operations.iter().any(
            |operation| matches!(operation, Operation::Gate(gate) if !gate.controls.is_empty()),
        );
        let context_theorem_ref = if use_controlled_context {
            descriptor.controlled_circuit_context_theorem_ref
        } else {
            descriptor.circuit_context_theorem_ref
        };
        let fingerprint =
            candidate_fingerprint(circuit, catalog.revision, descriptor, [index, index + 1]);

        result.candidates.push(RewriteCandidate {
            fingerprint_version: 3,
            fingerprint,
            rule_id,
            rule_version: descriptor.version,
            theorem_ref: descriptor.theorem_ref,
            circuit_context_theorem_ref: if context_theorem_ref.is_empty() {
                None
            } else {
                Some(context_theorem_ref)
            },
            proof_catalog_revision: catalog.revision,
            source_indices: [index, index + 1],
            source_operation_ids,
            replacement,
            local_proof_status: if catalog.trusted {
                ProofStatus::Verified
            } else {
                ProofStatus::Unverified
            },
            circuit_context_proof_status: if !supports_qci_controlled_embedded_context(circuit)
                || context_theorem_ref.is_empty()
            {
                ProofStatus::Unavailable
            } else if catalog.trusted {
                ProofStatus::Verified
            } else {
                ProofStatus::Unverified
            },
            structural_delta: StructuralDelta {
                operations_before: 2,
                operations_after: 1,
                operations_removed: 1,
            },
        });
    }

    Ok(result)
}

/// Checks the exact QCI subset covered by QProof's circuit-context theorems.
fn supports_qci_controlled_embedded_context(circuit: &Circuit) -> bool {
    circuit.num_qubits > 0
        && circuit.num_clbits == 0
        && circuit.required_features.is_empty()
        && circuit.optional_features.is_empty()
        && circuit.operations.iter().all(|operation| {
            let Operation::Gate(gate) = operation else {
                return false;
            };
            gate.targets.len() == 1
                && gate.params.is_empty()
                && matches!(
                    gate.gate,
                    Gate::I | Gate::X | Gate::Y | Gate::Z | Gate::H | Gate::S | Gate::Sdg
                )
        })
}

fn recognize_pair(
    left: &Operation,
    right: &Operation,
) -> Option<(RuleId, u32, Gate, Vec<Control>)> {
    let (Operation::Gate(left), Operation::Gate(right)) = (left, right) else {
        return None;
    };
    if left.targets.len() != 1
        || right.targets.len() != 1
        || left.targets[0] != right.targets[0]
        || left.controls != right.controls
        || !left.params.is_empty()
        || !right.params.is_empty()
    {
        return None;
    }

    let rule = match (left.gate, right.gate) {
        (Gate::X, Gate::X) => (RuleId::PauliXInvolution, Gate::I),
        (Gate::Y, Gate::Y) => (RuleId::PauliYInvolution, Gate::I),
        (Gate::Z, Gate::Z) => (RuleId::PauliZInvolution, Gate::I),
        (Gate::S, Gate::Sdg) | (Gate::Sdg, Gate::S) => (RuleId::PhaseSAdjointInverse, Gate::I),
        (Gate::S, Gate::S) => (RuleId::PhaseSSquareZ, Gate::Z),
        (Gate::H, Gate::H) => (RuleId::HadamardInvolution, Gate::I),
        _ => return None,
    };
    Some((rule.0, left.targets[0], rule.1, left.controls.clone()))
}

fn candidate_fingerprint(
    circuit: &Circuit,
    catalog_revision: &str,
    descriptor: &RuleDescriptor,
    source_indices: [usize; 2],
) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"QUANTULATE-X-QOPT-CANDIDATE-V3\0");
    hash_string(&mut hash, &circuit.ir_version);
    hash.update(circuit.num_qubits.to_le_bytes());
    hash.update(circuit.num_clbits.to_le_bytes());
    hash_strings(&mut hash, &circuit.required_features);
    hash_strings(&mut hash, &circuit.optional_features);
    hash.update((circuit.operations.len() as u64).to_le_bytes());
    for operation in &circuit.operations {
        hash_operation(&mut hash, operation);
    }
    hash_string(&mut hash, catalog_revision);
    hash_string(&mut hash, descriptor.id.stable_name());
    hash.update(descriptor.version.to_le_bytes());
    hash_string(&mut hash, descriptor.theorem_ref);
    hash_string(&mut hash, descriptor.circuit_context_theorem_ref);
    hash_string(&mut hash, descriptor.controlled_circuit_context_theorem_ref);
    hash_string(&mut hash, descriptor.precondition);
    hash.update([match descriptor.equivalence {
        EquivalenceKind::ExactOperator => 0,
        EquivalenceKind::UpToGlobalPhase => 1,
    }]);
    hash.update((source_indices[0] as u64).to_le_bytes());
    hash.update((source_indices[1] as u64).to_le_bytes());
    hash.finalize().into()
}

fn hash_string(hash: &mut Sha256, value: &str) {
    hash.update((value.len() as u64).to_le_bytes());
    hash.update(value.as_bytes());
}

fn hash_strings(hash: &mut Sha256, values: &[String]) {
    hash.update((values.len() as u64).to_le_bytes());
    for value in values {
        hash_string(hash, value);
    }
}

fn hash_optional_string(hash: &mut Sha256, value: Option<&str>) {
    match value {
        Some(value) => {
            hash.update([1]);
            hash_string(hash, value);
        }
        None => {
            hash.update([0]);
        }
    }
}

fn hash_operation(hash: &mut Sha256, operation: &Operation) {
    match operation {
        Operation::Gate(gate) => {
            hash.update([0]);
            hash.update([gate_tag(gate.gate)]);
            hash.update((gate.targets.len() as u64).to_le_bytes());
            for target in &gate.targets {
                hash.update(target.to_le_bytes());
            }
            hash.update((gate.params.len() as u64).to_le_bytes());
            for parameter in &gate.params {
                match parameter.parameter_type {
                    ParameterType::AngleF64Rad => hash.update([0]),
                };
                hash.update(parameter.value.to_bits().to_le_bytes());
            }
            hash.update((gate.controls.len() as u64).to_le_bytes());
            for control in &gate.controls {
                hash.update(control.qubit.to_le_bytes());
                hash.update([u8::from(control.value)]);
            }
            hash_optional_string(hash, gate.op_id.as_deref());
        }
        Operation::Measure {
            qubit,
            target,
            op_id,
        } => {
            hash.update([1]);
            hash.update(qubit.to_le_bytes());
            hash.update(target.to_le_bytes());
            hash_optional_string(hash, op_id.as_deref());
        }
        Operation::Reset { qubit, op_id } => {
            hash.update([2]);
            hash.update(qubit.to_le_bytes());
            hash_optional_string(hash, op_id.as_deref());
        }
        Operation::Barrier { qubits, op_id } => {
            hash.update([3]);
            hash.update((qubits.len() as u64).to_le_bytes());
            for qubit in qubits {
                hash.update(qubit.to_le_bytes());
            }
            hash_optional_string(hash, op_id.as_deref());
        }
    }
}

const fn gate_tag(gate: Gate) -> u8 {
    match gate {
        Gate::I => 0,
        Gate::X => 1,
        Gate::Y => 2,
        Gate::Z => 3,
        Gate::H => 4,
        Gate::S => 5,
        Gate::Sdg => 6,
        Gate::T => 7,
        Gate::Tdg => 8,
        Gate::Rx => 9,
        Gate::Ry => 10,
        Gate::Rz => 11,
        Gate::Cz => 12,
        Gate::Swap => 13,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantulate_x_qci::{Control, Parameter};

    fn gate(gate: Gate, qubit: u32, op_id: &str) -> Operation {
        let mut operation = GateOperation::new(gate, vec![qubit]);
        operation.op_id = Some(op_id.to_owned());
        Operation::Gate(operation)
    }

    #[test]
    fn generates_all_qproof_v1_adjacent_candidates_in_order() {
        let mut circuit = Circuit::new(1);
        circuit.operations = vec![
            gate(Gate::X, 0, "x-1"),
            gate(Gate::X, 0, "x-2"),
            gate(Gate::Y, 0, "y-1"),
            gate(Gate::Y, 0, "y-2"),
            gate(Gate::Z, 0, "z-1"),
            gate(Gate::Z, 0, "z-2"),
            gate(Gate::S, 0, "s-1"),
            gate(Gate::Sdg, 0, "sdg-1"),
            gate(Gate::Sdg, 0, "sdg-2"),
            gate(Gate::S, 0, "s-2"),
            gate(Gate::S, 0, "s-3"),
            gate(Gate::H, 0, "h-1"),
            gate(Gate::H, 0, "h-2"),
        ];
        let original = circuit.clone();
        let result = generate_candidates(&circuit, &ProofCatalog::qproof_v1()).unwrap();

        assert_eq!(circuit, original);
        assert_eq!(result.candidates.len(), 7);
        assert_eq!(
            result
                .candidates
                .iter()
                .map(|candidate| candidate.rule_id)
                .collect::<Vec<_>>(),
            vec![
                RuleId::PauliXInvolution,
                RuleId::PauliYInvolution,
                RuleId::PauliZInvolution,
                RuleId::PhaseSAdjointInverse,
                RuleId::PhaseSAdjointInverse,
                RuleId::PhaseSSquareZ,
                RuleId::HadamardInvolution,
            ]
        );
        assert_eq!(
            result.candidates[0].source_operation_ids[0].as_deref(),
            Some("x-1")
        );
        assert_eq!(result.candidates[5].replacement[0].gate, Gate::Z);
        assert_eq!(
            result.candidates[0].circuit_context_proof_status,
            ProofStatus::Verified
        );
        assert_eq!(
            result.candidates[0].circuit_context_theorem_ref,
            Some("QuantulateX.QProof.pauliXRule_qci_embedded_context")
        );
        assert_eq!(result.candidates[0].fingerprint_version, 3);

        let untrusted =
            ProofCatalog::from_untrusted("copied-but-unverified", ProofCatalog::qproof_v1().rules);
        let unverified = generate_candidates(&circuit, &untrusted).unwrap();
        assert_eq!(
            unverified.candidates[0].local_proof_status,
            ProofStatus::Unverified
        );
        assert_eq!(
            unverified.candidates[0].circuit_context_proof_status,
            ProofStatus::Unverified
        );
    }

    #[test]
    fn generates_controlled_candidates_with_identical_positive_and_negative_controls() {
        let mut circuit = Circuit::new(3);
        let mut left = GateOperation::new(Gate::X, vec![2]);
        left.controls = vec![
            Control {
                qubit: 0,
                value: true,
            },
            Control {
                qubit: 1,
                value: false,
            },
        ];
        let mut right = GateOperation::new(Gate::X, vec![2]);
        right.controls = left.controls.clone();
        circuit.operations = vec![Operation::Gate(left), Operation::Gate(right)];

        let result = generate_candidates(&circuit, &ProofCatalog::qproof_v1()).unwrap();
        assert_eq!(result.candidates.len(), 1);
        let candidate = &result.candidates[0];
        assert_eq!(candidate.rule_id, RuleId::PauliXInvolution);
        assert_eq!(
            candidate.circuit_context_proof_status,
            ProofStatus::Verified
        );
        assert_eq!(
            candidate.circuit_context_theorem_ref,
            Some("QuantulateX.QProof.pauliXRule_qci_controlled_embedded_context")
        );
        assert_eq!(candidate.replacement[0].gate, Gate::I);
        assert_eq!(
            candidate.replacement[0].controls,
            vec![
                Control {
                    qubit: 0,
                    value: true
                },
                Control {
                    qubit: 1,
                    value: false
                },
            ]
        );
        assert_eq!(candidate.fingerprint_version, 3);
    }

    #[test]
    fn controlled_phase_inverse_supports_both_orders_and_untrusted_catalogs() {
        let catalog = ProofCatalog::qproof_v1();
        for (first, second) in [(Gate::S, Gate::Sdg), (Gate::Sdg, Gate::S)] {
            let mut left = GateOperation::new(first, vec![1]);
            left.controls.push(Control {
                qubit: 0,
                value: false,
            });
            let mut right = GateOperation::new(second, vec![1]);
            right.controls = left.controls.clone();
            let mut circuit = Circuit::new(2);
            circuit.operations = vec![Operation::Gate(left), Operation::Gate(right)];

            let result = generate_candidates(&circuit, &catalog).unwrap();
            assert_eq!(result.candidates.len(), 1);
            let candidate = &result.candidates[0];
            assert_eq!(candidate.rule_id, RuleId::PhaseSAdjointInverse);
            assert_eq!(
                candidate.circuit_context_theorem_ref,
                Some(
                    "QuantulateX.QProof.phaseSAdjointInverseRule_qci_controlled_embedded_context_both_orders"
                )
            );
            assert_eq!(
                candidate.circuit_context_proof_status,
                ProofStatus::Verified
            );
            assert_eq!(candidate.replacement[0].gate, Gate::I);
            assert_eq!(
                candidate.replacement[0].controls,
                vec![Control {
                    qubit: 0,
                    value: false,
                }]
            );
        }

        let mut left = GateOperation::new(Gate::X, vec![1]);
        left.controls.push(Control {
            qubit: 0,
            value: true,
        });
        let mut right = GateOperation::new(Gate::X, vec![1]);
        right.controls = left.controls.clone();
        let mut circuit = Circuit::new(2);
        circuit.operations = vec![Operation::Gate(left), Operation::Gate(right)];
        let untrusted =
            ProofCatalog::from_untrusted("copied-controlled-catalog", catalog.rules.clone());
        let result = generate_candidates(&circuit, &untrusted).unwrap();
        assert_eq!(
            result.candidates[0].local_proof_status,
            ProofStatus::Unverified
        );
        assert_eq!(
            result.candidates[0].circuit_context_proof_status,
            ProofStatus::Unverified
        );
    }

    #[test]
    fn circuit_context_proof_requires_the_entire_circuit_to_fit_the_proved_subset() {
        let catalog = ProofCatalog::qproof_v1();

        let mut two_qubits = Circuit::new(2);
        two_qubits.operations = vec![
            gate(Gate::H, 1, "context-before"),
            gate(Gate::X, 0, "x-1"),
            gate(Gate::X, 0, "x-2"),
            gate(Gate::Z, 1, "context-after"),
        ];
        let result = generate_candidates(&two_qubits, &catalog).unwrap();
        assert_eq!(
            result.candidates[0].circuit_context_proof_status,
            ProofStatus::Verified
        );
        assert_eq!(
            result.candidates[0].circuit_context_theorem_ref,
            Some("QuantulateX.QProof.pauliXRule_qci_embedded_context")
        );

        let mut controlled = Circuit::new(2);
        let mut controlled_gate = GateOperation::new(Gate::X, vec![1]);
        controlled_gate.controls.push(Control {
            qubit: 0,
            value: true,
        });
        controlled.operations = vec![
            gate(Gate::X, 0, "x-1"),
            gate(Gate::X, 0, "x-2"),
            Operation::Gate(controlled_gate),
        ];
        let result = generate_candidates(&controlled, &catalog).unwrap();
        assert_eq!(
            result.candidates[0].circuit_context_proof_status,
            ProofStatus::Verified
        );
        assert_eq!(
            result.candidates[0].circuit_context_theorem_ref,
            Some("QuantulateX.QProof.pauliXRule_qci_controlled_embedded_context")
        );

        for multi_qubit_gate in [Gate::Cz, Gate::Swap] {
            let mut circuit = Circuit::new(2);
            circuit.operations = vec![
                gate(Gate::X, 0, "x-1"),
                gate(Gate::X, 0, "x-2"),
                Operation::Gate(GateOperation::new(multi_qubit_gate, vec![0, 1])),
            ];
            let result = generate_candidates(&circuit, &catalog).unwrap();
            assert_eq!(
                result.candidates[0].circuit_context_proof_status,
                ProofStatus::Unavailable
            );
        }

        let mut parameterized = Circuit::new(1);
        let mut rotation = GateOperation::new(Gate::Rx, vec![0]);
        rotation.params.push(Parameter::angle_radians(0.0));
        parameterized.operations = vec![
            gate(Gate::X, 0, "x-1"),
            gate(Gate::X, 0, "x-2"),
            Operation::Gate(rotation),
        ];
        let result = generate_candidates(&parameterized, &catalog).unwrap();
        assert_eq!(
            result.candidates[0].circuit_context_proof_status,
            ProofStatus::Unavailable
        );

        let mut t_gate = Circuit::new(1);
        t_gate.operations = vec![
            gate(Gate::X, 0, "x-1"),
            gate(Gate::X, 0, "x-2"),
            gate(Gate::T, 0, "t"),
        ];
        let result = generate_candidates(&t_gate, &catalog).unwrap();
        assert_eq!(
            result.candidates[0].circuit_context_proof_status,
            ProofStatus::Unavailable
        );

        let mut classical = Circuit::new(1);
        classical.num_clbits = 1;
        classical.operations = vec![gate(Gate::X, 0, "x-1"), gate(Gate::X, 0, "x-2")];
        let result = generate_candidates(&classical, &catalog).unwrap();
        assert_eq!(
            result.candidates[0].circuit_context_proof_status,
            ProofStatus::Unavailable
        );

        let mut feature = Circuit::new(1);
        feature
            .required_features
            .push("future.dynamic-control".to_owned());
        feature.operations = vec![gate(Gate::X, 0, "x-1"), gate(Gate::X, 0, "x-2")];
        let result = generate_candidates(&feature, &catalog).unwrap();
        assert_eq!(
            result.candidates[0].circuit_context_proof_status,
            ProofStatus::Unavailable
        );

        for trailing in [
            Operation::Measure {
                qubit: 0,
                target: 0,
                op_id: None,
            },
            Operation::Reset {
                qubit: 0,
                op_id: None,
            },
            Operation::Barrier {
                qubits: vec![0],
                op_id: None,
            },
        ] {
            let mut circuit = Circuit::new(1);
            if matches!(&trailing, Operation::Measure { .. }) {
                circuit.num_clbits = 1;
            }
            circuit.operations = vec![gate(Gate::X, 0, "x-1"), gate(Gate::X, 0, "x-2"), trailing];
            let result = generate_candidates(&circuit, &catalog).unwrap();
            assert_eq!(
                result.candidates[0].circuit_context_proof_status,
                ProofStatus::Unavailable
            );
        }
    }

    #[test]
    fn rejects_non_adjacent_controlled_parameterized_and_different_qubit_patterns() {
        let mut circuit = Circuit::new(2);
        circuit.operations = vec![
            gate(Gate::X, 0, "x-1"),
            gate(Gate::H, 1, "h"),
            gate(Gate::X, 0, "x-2"),
        ];
        let result = generate_candidates(&circuit, &ProofCatalog::qproof_v1()).unwrap();
        assert!(result.candidates.is_empty());

        let mut controlled_left = GateOperation::new(Gate::X, vec![1]);
        controlled_left.controls.push(Control {
            qubit: 0,
            value: true,
        });
        let mut controlled_right = GateOperation::new(Gate::X, vec![1]);
        controlled_right.controls.push(Control {
            qubit: 0,
            value: false,
        });
        circuit.operations = vec![
            Operation::Gate(controlled_left),
            Operation::Gate(controlled_right),
        ];
        assert!(generate_candidates(&circuit, &ProofCatalog::qproof_v1())
            .unwrap()
            .candidates
            .is_empty());

        let mut rotation = GateOperation::new(Gate::Rx, vec![0]);
        rotation.params.push(Parameter::angle_radians(0.0));
        circuit.operations = vec![Operation::Gate(rotation.clone()), Operation::Gate(rotation)];
        assert!(generate_candidates(&circuit, &ProofCatalog::qproof_v1())
            .unwrap()
            .candidates
            .is_empty());
    }

    #[test]
    fn barriers_and_measurements_break_adjacency() {
        let mut circuit = Circuit::new(1);
        circuit.num_clbits = 1;
        circuit.operations = vec![
            gate(Gate::X, 0, "x-1"),
            Operation::Barrier {
                qubits: vec![0],
                op_id: None,
            },
            gate(Gate::X, 0, "x-2"),
            Operation::Measure {
                qubit: 0,
                target: 0,
                op_id: None,
            },
        ];
        assert!(generate_candidates(&circuit, &ProofCatalog::qproof_v1())
            .unwrap()
            .candidates
            .is_empty());
    }

    #[test]
    fn rejects_missing_or_incompatible_proof_catalog_entries() {
        let mut circuit = Circuit::new(1);
        circuit.operations = vec![gate(Gate::X, 0, "x-1"), gate(Gate::X, 0, "x-2")];

        let empty = ProofCatalog::from_untrusted("test-revision", Vec::new());
        let result = generate_candidates(&circuit, &empty).unwrap();
        assert_eq!(result.rejected[0].reason, RejectionReason::MissingRule);

        let mut rules = ProofCatalog::qproof_v1().rules;
        rules[0].version = 2;
        let catalog = ProofCatalog::from_untrusted("test-version-mismatch", rules);
        let result = generate_candidates(&circuit, &catalog).unwrap();
        assert_eq!(
            result.rejected[0].reason,
            RejectionReason::RuleVersionMismatch {
                expected: 1,
                actual: 2
            }
        );

        let mut rules = ProofCatalog::qproof_v1().rules;
        rules[0].theorem_ref = "";
        let catalog = ProofCatalog::from_untrusted("test-missing-theorem", rules);
        let result = generate_candidates(&circuit, &catalog).unwrap();
        assert_eq!(
            result.rejected[0].reason,
            RejectionReason::MissingTheoremReference
        );

        let mut rules = ProofCatalog::qproof_v1().rules;
        rules[0].equivalence = EquivalenceKind::UpToGlobalPhase;
        let catalog = ProofCatalog::from_untrusted("test-phase-only", rules);
        let result = generate_candidates(&circuit, &catalog).unwrap();
        assert_eq!(
            result.rejected[0].reason,
            RejectionReason::NonExactEquivalence
        );
    }

    #[test]
    fn fingerprints_are_deterministic_and_sensitive_to_circuit_changes() {
        let mut circuit = Circuit::new(1);
        circuit.operations = vec![gate(Gate::X, 0, "x-1"), gate(Gate::X, 0, "x-2")];
        let catalog = ProofCatalog::qproof_v1();
        let first = generate_candidates(&circuit, &catalog).unwrap();
        let second = generate_candidates(&circuit, &catalog).unwrap();
        assert_eq!(
            first.candidates[0].fingerprint,
            second.candidates[0].fingerprint
        );

        circuit.operations[0] = gate(Gate::X, 0, "changed-id");
        let changed = generate_candidates(&circuit, &catalog).unwrap();
        assert_ne!(
            first.candidates[0].fingerprint,
            changed.candidates[0].fingerprint
        );

        let mut changed_catalog = catalog.clone();
        changed_catalog.rules[0].theorem_ref = "QuantulateX.QProof.changedTheorem";
        let changed_proof = generate_candidates(&circuit, &changed_catalog).unwrap();
        assert_ne!(
            changed.candidates[0].fingerprint,
            changed_proof.candidates[0].fingerprint
        );

        let mut changed_context_catalog = catalog.clone();
        changed_context_catalog.rules[0].circuit_context_theorem_ref =
            "QuantulateX.QProof.changedContextTheorem";
        let changed_context = generate_candidates(&circuit, &changed_context_catalog).unwrap();
        assert_ne!(
            changed.candidates[0].fingerprint,
            changed_context.candidates[0].fingerprint
        );

        let mut changed_controlled_context_catalog = catalog.clone();
        changed_controlled_context_catalog.rules[0].controlled_circuit_context_theorem_ref =
            "QuantulateX.QProof.changedControlledContextTheorem";
        let changed_controlled_context =
            generate_candidates(&circuit, &changed_controlled_context_catalog).unwrap();
        assert_ne!(
            changed.candidates[0].fingerprint,
            changed_controlled_context.candidates[0].fingerprint
        );
    }

    #[test]
    fn invalid_qci_is_rejected_before_candidate_generation() {
        let mut circuit = Circuit::new(1);
        circuit.operations = vec![gate(Gate::X, 1, "out-of-range")];
        assert!(matches!(
            generate_candidates(&circuit, &ProofCatalog::qproof_v1()),
            Err(OptimizationError::InvalidCircuit(_))
        ));
    }
}
