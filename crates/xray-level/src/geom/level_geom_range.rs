/// Buffer and first index of a visual's packed vertices or indices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelGeomRange {
  pub buffer: u32,
  pub start: u32,
}
