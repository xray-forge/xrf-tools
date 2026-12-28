use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::read::inspect::game_inspect_relative::GameInspectRelative;

/// Object `goto` moves to. A held object is shown at its outermost holder.
#[derive(Clone, Debug, PartialEq)]
pub struct GameGotoObject {
  pub(crate) id: ObjectId,
  /// Name.
  pub(crate) name: String,
  /// Name of the level it is shown on; `None` when none.
  pub(crate) level: Option<String>,
  /// Position it is shown at, in engine space.
  pub position: Vec3,
  /// Outermost holder, when the object is held.
  pub(crate) holder: Option<GameInspectRelative>,
}
