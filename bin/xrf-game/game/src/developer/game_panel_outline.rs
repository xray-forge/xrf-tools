use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

/// The object an open panel outlines in the view: its id, and where its last read placed it in the engine's space,
/// none before the first read came.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GamePanelOutline {
  /// The object outlined.
  pub id: ObjectId,
  /// Where its last read placed it, in the engine's space; none before the first read came.
  pub position: Option<Vec3>,
}
