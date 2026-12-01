use xrf_math::glam::Vec3;

use crate::read::inspect::game_inspect_relative::GameInspectRelative;

/// An object `goto` goes to, as the goto read copies it: its name, and where it is shown, which for an object held by
/// another (an item a stalker carries, drawn as nothing of its own) is where its outermost holder stands.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameGotoObject {
  /// Its name.
  pub name: String,
  /// The graph level it is shown on, none where it stands on none.
  pub level: Option<u8>,
  /// Where it is shown, in engine space.
  pub position: Vec3,
  /// The outermost object holding it, whose place it is shown at; none for an object nothing holds.
  pub holder: Option<GameInspectRelative>,
}
