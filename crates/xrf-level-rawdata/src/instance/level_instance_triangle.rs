use xrf_math::glam::{DVec2, DVec3};

/// Static triangle of the level: its texture's number in the library, its corners, and its source visual.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LevelInstanceTriangle {
  pub(crate) texture: u32,
  pub(crate) points: [DVec3; 3],
  pub(crate) uvs: [DVec2; 3],
  /// Index of its visual in the list the index was built from.
  pub(crate) visual: u32,
  /// Index among the visual's triangles.
  pub(crate) index: u32,
  pub(crate) is_claimed: bool,
}
