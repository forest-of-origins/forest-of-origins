//! `petgraph`-backed DAG engine and graph-level invariant checks for `FOO-Spec`.

use std::collections::BTreeMap;

use foo_core::{CladeId, EdgeSource, EdgeType, PhylogeneticEdge};
use petgraph::algo::is_cyclic_directed;
use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::visit::EdgeFiltered;
use thiserror::Error;

/// Errors raised by graph invariant verification rules (`INV-*`).
#[derive(Debug, Error, PartialEq, Eq)]
pub enum GraphError {
    #[error("INV-DAG-ACYCLIC violated: directed cycle detected in phylogenetic backbone")]
    BackboneCycleDetected,
}

/// Directed phylogenetic graph built from validated L1 edges.
#[derive(Debug, Default)]
pub struct FooGraph {
    graph: DiGraph<CladeId, EdgeType>,
    node_indices: BTreeMap<CladeId, NodeIndex>,
}

impl FooGraph {
    pub fn from_edges(edges: &[PhylogeneticEdge]) -> Self {
        let mut this = Self::default();
        for edge in edges {
            let target_idx = this.ensure_node(&edge.target_id);
            if let EdgeSource::Clade(source_id) = &edge.source {
                let source_idx = this.ensure_node(source_id);
                this.graph.add_edge(source_idx, target_idx, edge.edge_type);
            }
        }
        this
    }

    fn ensure_node(&mut self, id: &CladeId) -> NodeIndex {
        if let Some(&idx) = self.node_indices.get(id) {
            idx
        } else {
            let idx = self.graph.add_node(id.clone());
            self.node_indices.insert(id.clone(), idx);
            idx
        }
    }

    pub fn node_count(&self) -> usize {
        self.graph.node_count()
    }

    pub fn edge_count(&self) -> usize {
        self.graph.edge_count()
    }

    /// Enforces `INV-DAG-ACYCLIC` on the backbone inheritance subgraph
    /// (`VerticalDescent`, `HybridOrigin`, and `MemeticBranch`).
    pub fn check_backbone_acyclic(&self) -> Result<(), GraphError> {
        let backbone =
            EdgeFiltered::from_fn(&self.graph, |edge_ref| edge_ref.weight().is_backbone());
        if is_cyclic_directed(&backbone) {
            Err(GraphError::BackboneCycleDetected)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use foo_core::EpistemicProfile;

    fn edge(id: &str, source: &str, target: &str, edge_type: EdgeType) -> PhylogeneticEdge {
        PhylogeneticEdge {
            id: id.into(),
            source: EdgeSource::Clade(CladeId(source.into())),
            target_id: CladeId(target.into()),
            edge_type,
            weight: None,
            epistemic: EpistemicProfile::Resolved {
                confidence: 1.0,
                evidence_ids: Vec::new(),
            },
        }
    }

    #[test]
    fn valid_backbone_dag_passes() {
        let edges = vec![
            edge("e1", "c1", "c2", EdgeType::VerticalDescent),
            edge("e2", "c2", "c3", EdgeType::HybridOrigin),
            edge("e3", "c1", "c3", EdgeType::MemeticBranch),
        ];
        let graph = FooGraph::from_edges(&edges);
        assert_eq!(graph.node_count(), 3);
        assert_eq!(graph.edge_count(), 3);
        assert_eq!(graph.check_backbone_acyclic(), Ok(()));
    }

    #[test]
    fn backbone_cycle_is_rejected() {
        let edges = vec![
            edge("e1", "c1", "c2", EdgeType::VerticalDescent),
            edge("e2", "c2", "c3", EdgeType::HybridOrigin),
            edge("e3", "c3", "c1", EdgeType::MemeticBranch),
        ];
        let graph = FooGraph::from_edges(&edges);
        assert_eq!(
            graph.check_backbone_acyclic(),
            Err(GraphError::BackboneCycleDetected)
        );
    }

    #[test]
    fn horizontal_transfer_back_edge_does_not_violate_backbone_dag() {
        let edges = vec![
            edge("e1", "c1", "c2", EdgeType::VerticalDescent),
            edge("e2", "c2", "c3", EdgeType::VerticalDescent),
            edge("e3", "c3", "c1", EdgeType::HorizontalTransfer),
            edge("e4", "c3", "c2", EdgeType::EngineeredBy),
        ];
        let graph = FooGraph::from_edges(&edges);
        assert_eq!(graph.check_backbone_acyclic(), Ok(()));
    }
}
