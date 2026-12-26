/// Start of a geometry's vertices and indices within an item's writes, in its layout's vertices and in indices.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticGeometryBase {
  pub vertex_start: u32,
  pub index_start: u32,
}
