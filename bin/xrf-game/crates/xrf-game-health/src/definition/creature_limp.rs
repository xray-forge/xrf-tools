use serde::Serialize;
use xrf_game_definition::Definition;

/// Limits of health or stamina at which a creature limps and cannot run. The higher end limit keeps the limp from
/// flickering at the start limit.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct CreatureLimp {
  /// Value below which the limp starts.
  #[field(min = 0)]
  pub begin: f32,
  /// Value above which the limp may end.
  #[field(min = 0)]
  pub end: f32,
}
