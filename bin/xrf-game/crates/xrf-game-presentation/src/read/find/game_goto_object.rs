use xrf_math::glam::Vec3;

use crate::read::inspect::game_inspect_relative::GameInspectRelative;

/// `goto` target: name and shown position, which for a held object is its outermost holder's.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameGotoObject {
  /// Name.
  pub(crate) name: String,
  /// Shown graph level; `None` when none.
  pub(crate) level: Option<u8>,
  /// Shown position in engine space.
  pub(crate) position: Vec3,
  /// Outermost holder whose place it is shown at, if held.
  pub(crate) holder: Option<GameInspectRelative>,
}
