use xrf_game_serialization::StateSerialize;

use crate::state::weapon_state::WeaponState;

/// Hud motion that a drawn weapon plays, as X-Ray's `CHudItem::PlayHUDMotion` keeps it. Times are microseconds of loop
/// time.
#[derive(Clone, Debug, PartialEq, Eq, StateSerialize)]
pub struct WeaponMotionPlay {
  /// Alias of the motion, the `anm_*` key of an X-Ray hud section.
  pub alias: String,
  /// Index of the variant drawn for the alias.
  pub variant: u8,
  pub started: u64,
  /// End of the motion. `None` for a loop, which never ends a state.
  pub end: Option<u64>,
  /// State that the motion's end and marks report to (`m_startedMotionState`).
  #[state(required)]
  pub state: WeaponState,
  /// Time of the reload mark, before the motion's end. `None` once passed, or without a mark.
  pub mark: Option<u64>,
}
