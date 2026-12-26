/// Links from a skinned model's vertices to its bones, two words a vertex in vertex order.
///
/// The first word holds four bone indices as bytes, the second their weights. A vertex without weight keeps its stored
/// position.
#[derive(Clone, Debug)]
pub struct StaticModelSkin {
  pub links: Vec<u32>,
  /// Number of bones of the skeleton; each placed object reserves a matrix for every one.
  pub bones: u32,
}
