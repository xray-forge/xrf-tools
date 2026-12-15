use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

/// Object an open panel outlines: id and last read position in engine space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GamePanelOutline {
  /// Outlined object.
  pub(crate) id: ObjectId,
  /// Last read position in engine space; `None` before the first read.
  pub(crate) position: Option<Vec3>,
}
