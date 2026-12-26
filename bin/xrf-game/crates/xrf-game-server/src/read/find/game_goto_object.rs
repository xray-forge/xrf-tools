use xrf_math::glam::Vec3;

use crate::read::inspect::game_inspect_relative::GameInspectRelative;

/// Object `goto` moves to. A held object is shown at its outermost holder.
#[derive(Clone, Debug, PartialEq)]
pub struct GameGotoObject {
  /// Name.
  pub(crate) name: String,
  /// Graph level it is shown on; `None` when none.
  pub(crate) level: Option<u8>,
  /// Position it is shown at, in engine space.
  pub position: Vec3,
  /// Outermost holder, when the object is held.
  pub(crate) holder: Option<GameInspectRelative>,
}
