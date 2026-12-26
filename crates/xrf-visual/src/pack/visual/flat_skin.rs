/// Skinning links of one submesh, four per vertex.
pub(crate) struct FlatSkin {
  pub(crate) indices: Vec<u16>,
  pub(crate) weights: Vec<f32>,
}
