use super::stream::StreamLabel;

/// A directed edge between two [`Node`]s, labelled with a media stream.
///
/// Edges are maintained implicitly via the `inputs` and `outputs` fields of
/// [`Node`]; this struct exists so consumers can reason about the graph as a
/// standalone adjacency list when needed.
///
/// [`Node`]: super::node::Node
#[derive(Debug, Clone)]
pub struct Edge {
    /// Source node id.
    pub from: String,
    /// Destination node id.
    pub to: String,
    /// Stream label flowing across this edge.
    pub stream: StreamLabel,
}
