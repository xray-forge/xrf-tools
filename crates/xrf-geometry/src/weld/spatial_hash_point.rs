/// A point of a [`super::spatial_hash::SpatialHash`]: the cell it stands in, and the point added to that cell before
/// it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SpatialHashPoint {
  pub(crate) cell: [i32; 3],
  pub(crate) previous: Option<u32>,
}
