use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

/// Object an open panel outlines: id and last read position in engine space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GamePanelOutline {
  /// Outlined object.
  pub id: ObjectId,
  /// Last read position in engine space; `None` before the first read.
  pub position: Option<Vec3>,
}
