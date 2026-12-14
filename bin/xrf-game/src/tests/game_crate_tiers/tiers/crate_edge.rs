/// A crate's dependency on another of the graph, and the manifest table declaring it.
pub(crate) struct CrateEdge {
  pub(crate) name: String,
  pub(crate) table: String,
}
