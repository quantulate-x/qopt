//! A small, deterministic equality-saturation substrate for QOpt.
//!
//! This module deliberately does not define quantum rewrite rules. Callers are
//! responsible for supplying only equivalences backed by QProof. The e-graph
//! stores equalities; it does not prove them.

pub mod qci;

use std::collections::HashMap;

/// Stable index of an e-class. IDs may become aliases after union operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id(pub u32);

/// An operator application whose children are e-class IDs.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ENode {
    pub op: String,
    pub children: Vec<Id>,
}

impl ENode {
    pub fn new(op: impl Into<String>, children: Vec<Id>) -> Self {
        Self {
            op: op.into(),
            children,
        }
    }

    pub fn leaf(op: impl Into<String>) -> Self {
        Self::new(op, Vec::new())
    }
}

#[derive(Debug, Clone)]
struct EClass {
    parent: Id,
    rank: u8,
    nodes: Vec<ENode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EGraphError {
    InvalidId(Id),
    TooManyClasses,
    ResourceLimit,
}

impl std::fmt::Display for EGraphError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidId(id) => write!(f, "invalid e-class id {}", id.0),
            Self::TooManyClasses => write!(f, "e-graph exceeded the supported class ID range"),
            Self::ResourceLimit => write!(f, "e-graph resource budget exhausted"),
        }
    }
}

impl std::error::Error for EGraphError {}

/// Congruence-closed equivalence graph.
#[derive(Debug, Clone, Default)]
pub struct EGraph {
    classes: Vec<EClass>,
    memo: HashMap<ENode, Id>,
    e_node_count: usize,
    limits: Option<(usize, usize)>,
}

impl EGraph {
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a graph whose allocated e-node/e-class slots are bounded from
    /// the first insertion. The slot bound is intentionally conservative:
    /// union-find keeps class IDs allocated after classes are merged.
    pub fn with_limits(limits: SaturationLimits) -> Self {
        Self {
            limits: Some((limits.e_nodes, limits.e_classes)),
            ..Self::default()
        }
    }

    fn set_limits(&mut self, limits: SaturationLimits) {
        self.limits = Some((limits.e_nodes, limits.e_classes));
    }

    fn allocated_limit_reached(&self) -> Option<SaturationStopReason> {
        let (max_nodes, max_classes) = self.limits?;
        let allocated = self.classes.len();
        if allocated >= max_nodes {
            Some(SaturationStopReason::ENodeLimit)
        } else if allocated >= max_classes {
            Some(SaturationStopReason::EClassLimit)
        } else {
            None
        }
    }

    pub fn class_count(&self) -> usize {
        self.classes
            .iter()
            .enumerate()
            .filter(|(i, class)| class.parent.0 as usize == *i)
            .count()
    }

    pub fn e_node_count(&self) -> usize {
        self.e_node_count
    }

    pub fn is_empty(&self) -> bool {
        self.classes.is_empty()
    }

    pub fn add(&mut self, mut node: ENode) -> Result<Id, EGraphError> {
        for child in &mut node.children {
            *child = self.find(*child)?;
        }
        if let Some(id) = self.memo.get(&node).copied() {
            return self.find(id);
        }
        if self.allocated_limit_reached().is_some() {
            return Err(EGraphError::ResourceLimit);
        }
        let raw = u32::try_from(self.classes.len()).map_err(|_| EGraphError::TooManyClasses)?;
        let id = Id(raw);
        self.classes.push(EClass {
            parent: id,
            rank: 0,
            nodes: vec![node.clone()],
        });
        self.memo.insert(node, id);
        self.e_node_count += 1;
        Ok(id)
    }

    pub fn add_expr(&mut self, op: impl Into<String>, children: &[Id]) -> Result<Id, EGraphError> {
        self.add(ENode::new(op, children.to_vec()))
    }

    pub fn find(&mut self, id: Id) -> Result<Id, EGraphError> {
        let index = id.0 as usize;
        if index >= self.classes.len() {
            return Err(EGraphError::InvalidId(id));
        }
        let parent = self.classes[index].parent;
        if parent != id {
            let root = self.find(parent)?;
            self.classes[index].parent = root;
            Ok(root)
        } else {
            Ok(id)
        }
    }

    pub fn union(&mut self, left: Id, right: Id) -> Result<Id, EGraphError> {
        let mut left = self.find(left)?;
        let mut right = self.find(right)?;
        if left == right {
            return Ok(left);
        }
        let li = left.0 as usize;
        let ri = right.0 as usize;
        if self.classes[li].rank < self.classes[ri].rank {
            std::mem::swap(&mut left, &mut right);
        }
        let li = left.0 as usize;
        let ri = right.0 as usize;
        self.classes[ri].parent = left;
        let child_nodes = std::mem::take(&mut self.classes[ri].nodes);
        self.classes[li].nodes.extend(child_nodes);
        if self.classes[li].rank == self.classes[ri].rank {
            self.classes[li].rank = self.classes[li].rank.saturating_add(1);
        }
        Ok(left)
    }

    /// Restores hash-consing and congruence after one or more unions.
    pub fn rebuild(&mut self) -> Result<(), EGraphError> {
        loop {
            let mut memo = HashMap::<ENode, Id>::new();
            let mut collisions = Vec::new();
            let roots: Vec<Id> = self
                .classes
                .iter()
                .enumerate()
                .filter_map(|(i, class)| (class.parent.0 as usize == i).then_some(Id(i as u32)))
                .collect();

            for root in &roots {
                let index = root.0 as usize;
                let nodes = std::mem::take(&mut self.classes[index].nodes);
                let mut unique = Vec::with_capacity(nodes.len());
                for mut node in nodes {
                    for child in &mut node.children {
                        *child = self.find(*child)?;
                    }
                    if let Some(existing) = memo.get(&node).copied() {
                        collisions.push((*root, existing));
                    } else {
                        memo.insert(node.clone(), *root);
                        unique.push(node);
                    }
                }
                self.classes[index].nodes = unique;
            }

            let mut merged = false;
            for (left, right) in collisions {
                if self.find(left)? != self.find(right)? {
                    self.union(left, right)?;
                    merged = true;
                }
            }
            if !merged {
                self.memo = memo;
                self.e_node_count = self
                    .classes
                    .iter()
                    .enumerate()
                    .filter(|(i, class)| class.parent.0 as usize == *i)
                    .map(|(_, class)| class.nodes.len())
                    .sum();
                return Ok(());
            }
        }
    }

    pub fn nodes(&mut self, id: Id) -> Result<Vec<ENode>, EGraphError> {
        let root = self.find(id)?;
        Ok(self.classes[root.0 as usize].nodes.clone())
    }
}

/// Hard ceilings for allocated graph storage and rewrite iterations.
///
/// E-node/e-class ceilings bound allocated class slots, not only live roots:
/// union-find retains IDs after merges, so this conservative measure also
/// bounds storage retained by the graph. Use EGraph::with_limits when
/// constructing the initial graph; saturate applies the same limits to
/// subsequent rewrite passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaturationLimits {
    pub iterations: usize,
    pub e_nodes: usize,
    pub e_classes: usize,
}

impl Default for SaturationLimits {
    fn default() -> Self {
        Self {
            iterations: 30,
            e_nodes: 100_000,
            e_classes: 50_000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaturationStopReason {
    Saturated,
    IterationLimit,
    ENodeLimit,
    EClassLimit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaturationReport {
    pub iterations: usize,
    pub stop_reason: SaturationStopReason,
    pub e_nodes: usize,
    pub e_classes: usize,
}

/// Runs caller-supplied rewrite passes until they stop changing the graph or a
/// resource limit is reached. The callback must report whether it added any
/// equalities; QOpt's future QProof adapter will be the trusted rule source.
pub fn saturate<F>(
    graph: &mut EGraph,
    limits: SaturationLimits,
    mut apply_rewrites: F,
) -> Result<SaturationReport, EGraphError>
where
    F: FnMut(&mut EGraph) -> bool,
{
    graph.set_limits(limits);
    for iteration in 0..=limits.iterations {
        graph.rebuild()?;
        if let Some(stop_reason) = graph.allocated_limit_reached() {
            return Ok(SaturationReport {
                iterations: iteration,
                stop_reason,
                e_nodes: graph.e_node_count(),
                e_classes: graph.class_count(),
            });
        }
        let classes = graph.class_count();
        let nodes = graph.e_node_count();
        if nodes >= limits.e_nodes {
            return Ok(SaturationReport {
                iterations: iteration,
                stop_reason: SaturationStopReason::ENodeLimit,
                e_nodes: nodes,
                e_classes: classes,
            });
        }
        if classes >= limits.e_classes {
            return Ok(SaturationReport {
                iterations: iteration,
                stop_reason: SaturationStopReason::EClassLimit,
                e_nodes: nodes,
                e_classes: classes,
            });
        }
        if iteration == limits.iterations {
            return Ok(SaturationReport {
                iterations: iteration,
                stop_reason: SaturationStopReason::IterationLimit,
                e_nodes: nodes,
                e_classes: classes,
            });
        }
        let changed = apply_rewrites(graph);
        if let Some(stop_reason) = graph.allocated_limit_reached() {
            return Ok(SaturationReport {
                iterations: iteration + 1,
                stop_reason,
                e_nodes: graph.e_node_count(),
                e_classes: graph.class_count(),
            });
        }
        if !changed {
            graph.rebuild()?;
            return Ok(SaturationReport {
                iterations: iteration + 1,
                stop_reason: SaturationStopReason::Saturated,
                e_nodes: graph.e_node_count(),
                e_classes: graph.class_count(),
            });
        }
    }
    unreachable!("the iteration loop always returns")
}

/// Converts an e-class into a concrete expression using a caller-provided total cost.
/// The callback receives the operator and the already-computed child costs, and must
/// return the complete cost of that node including its children.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedExpr {
    pub op: String,
    pub children: Vec<ExtractedExpr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Extraction {
    pub expression: ExtractedExpr,
    pub cost: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExtractError {
    Graph(EGraphError),
    NoFiniteRepresentative,
    InvalidCost,
}

impl From<EGraphError> for ExtractError {
    fn from(value: EGraphError) -> Self {
        Self::Graph(value)
    }
}

/// Finds a minimum-cost acyclic representative by iterative relaxation.
/// Costs must be finite and non-negative; cyclic-only classes are not extractable.
pub fn extract<F>(
    graph: &mut EGraph,
    root: Id,
    mut node_cost: F,
) -> Result<Extraction, ExtractError>
where
    F: FnMut(&str, &[f64]) -> f64,
{
    graph.rebuild()?;
    let root = graph.find(root)?;
    let roots: Vec<Id> = graph
        .classes
        .iter()
        .enumerate()
        .filter_map(|(i, class)| (class.parent.0 as usize == i).then_some(Id(i as u32)))
        .collect();
    let mut best: HashMap<Id, (f64, ENode)> = HashMap::new();

    for _ in 0..=roots.len() {
        let mut changed = false;
        for class_id in &roots {
            for node in graph.classes[class_id.0 as usize].nodes.clone() {
                let mut child_costs = Vec::with_capacity(node.children.len());
                let mut ready = true;
                for child in &node.children {
                    let child = graph.find(*child)?;
                    if let Some((cost, _)) = best.get(&child) {
                        child_costs.push(*cost);
                    } else {
                        ready = false;
                        break;
                    }
                }
                if !ready {
                    continue;
                }
                let own_cost = node_cost(&node.op, &child_costs);
                if !own_cost.is_finite() || own_cost < 0.0 {
                    return Err(ExtractError::InvalidCost);
                }
                let total = own_cost;
                let improve = best.get(class_id).is_none_or(|(old, _)| total < *old);
                if improve {
                    best.insert(*class_id, (total, node));
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }

    fn build(
        graph: &mut EGraph,
        id: Id,
        best: &HashMap<Id, (f64, ENode)>,
    ) -> Result<ExtractedExpr, ExtractError> {
        let id = graph.find(id)?;
        let (_, node) = best.get(&id).ok_or(ExtractError::NoFiniteRepresentative)?;
        let children = node
            .children
            .iter()
            .map(|child| build(graph, *child, best))
            .collect::<Result<_, _>>()?;
        Ok(ExtractedExpr {
            op: node.op.clone(),
            children,
        })
    }

    let (cost, _) = best
        .get(&root)
        .ok_or(ExtractError::NoFiniteRepresentative)?;
    Ok(Extraction {
        expression: build(graph, root, &best)?,
        cost: *cost,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_conses_identical_nodes_and_rebuilds_congruence() {
        let mut graph = EGraph::new();
        let a = graph.add(ENode::leaf("a")).unwrap();
        let b = graph.add(ENode::leaf("b")).unwrap();
        let fa = graph.add_expr("f", &[a]).unwrap();
        let fb = graph.add_expr("f", &[b]).unwrap();
        assert_ne!(fa, fb);
        graph.union(a, b).unwrap();
        graph.rebuild().unwrap();
        assert_eq!(graph.find(fa).unwrap(), graph.find(fb).unwrap());
        assert_eq!(graph.e_node_count(), 3);
    }

    #[test]
    fn extraction_selects_lowest_cost_tree() {
        let mut graph = EGraph::new();
        let x = graph.add(ENode::leaf("x")).unwrap();
        let expensive = graph.add_expr("expensive", &[x]).unwrap();
        let cheap = graph.add(ENode::leaf("cheap")).unwrap();
        graph.union(expensive, cheap).unwrap();
        let result = extract(&mut graph, expensive, |op, children| match op {
            "cheap" => 1.0,
            "x" => 1.0,
            "expensive" => children[0] + 10.0,
            _ => 100.0,
        })
        .unwrap();
        assert_eq!(result.expression.op, "cheap");
        assert_eq!(result.cost, 1.0);
    }

    #[test]
    fn extraction_cost_callback_can_include_child_costs() {
        let mut graph = EGraph::new();
        let leaf = graph.add(ENode::leaf("leaf")).unwrap();
        let root = graph.add_expr("parent", &[leaf]).unwrap();
        let result = extract(&mut graph, root, |op, children| match op {
            "leaf" => 2.0,
            "parent" => children[0] + 3.0,
            _ => 100.0,
        })
        .unwrap();
        assert_eq!(result.cost, 5.0);
    }

    #[test]
    fn saturation_stops_when_no_rewrite_applies() {
        let mut graph = EGraph::new();
        graph.add(ENode::leaf("x")).unwrap();
        let report = saturate(&mut graph, SaturationLimits::default(), |_| false).unwrap();
        assert_eq!(report.stop_reason, SaturationStopReason::Saturated);
    }

    #[test]
    fn saturation_reports_budget_exhaustion_without_claiming_optimality() {
        let mut graph = EGraph::new();
        graph.add(ENode::leaf("x")).unwrap();
        let report = saturate(
            &mut graph,
            SaturationLimits {
                iterations: 1,
                e_nodes: 10,
                e_classes: 10,
            },
            |_| true,
        )
        .unwrap();
        assert_eq!(report.stop_reason, SaturationStopReason::IterationLimit);
    }

    #[test]
    fn initial_graph_construction_obeys_limits() {
        let limits = SaturationLimits {
            iterations: 10,
            e_nodes: 2,
            e_classes: 10,
        };
        let mut graph = EGraph::with_limits(limits);
        graph.add(ENode::leaf("first")).unwrap();
        graph.add(ENode::leaf("second")).unwrap();
        assert_eq!(
            graph.add(ENode::leaf("third")),
            Err(EGraphError::ResourceLimit)
        );
        assert_eq!(graph.classes.len(), 2);
    }

    #[test]
    fn rewrite_pass_cannot_allocate_past_e_node_budget() {
        let mut graph = EGraph::new();
        graph.add(ENode::leaf("seed")).unwrap();
        let report = saturate(
            &mut graph,
            SaturationLimits {
                iterations: 10,
                e_nodes: 4,
                e_classes: 20,
            },
            |graph| {
                for index in 0..100 {
                    if graph
                        .add(ENode::leaf(format!("candidate-{index}")))
                        .is_err()
                    {
                        break;
                    }
                }
                true
            },
        )
        .unwrap();

        assert_eq!(report.stop_reason, SaturationStopReason::ENodeLimit);
        assert_eq!(graph.classes.len(), 4);
        assert_eq!(graph.e_node_count(), 4);
    }

    #[test]
    fn rewrite_pass_cannot_allocate_past_e_class_budget() {
        let mut graph = EGraph::new();
        graph.add(ENode::leaf("seed")).unwrap();
        let report = saturate(
            &mut graph,
            SaturationLimits {
                iterations: 10,
                e_nodes: 20,
                e_classes: 3,
            },
            |graph| {
                for index in 0..100 {
                    if graph
                        .add(ENode::leaf(format!("candidate-{index}")))
                        .is_err()
                    {
                        break;
                    }
                }
                true
            },
        )
        .unwrap();

        assert_eq!(report.stop_reason, SaturationStopReason::EClassLimit);
        assert_eq!(graph.classes.len(), 3);
        assert_eq!(graph.e_node_count(), 3);
    }

    #[test]
    fn rejects_invalid_ids() {
        let mut graph = EGraph::new();
        assert_eq!(graph.find(Id(99)), Err(EGraphError::InvalidId(Id(99))));
    }
}
