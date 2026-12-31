use xrf_game_serialization::StateSerialize;

use crate::hud::weapon_action::WeaponAction;
use crate::state::weapon_state::WeaponState;

/// Hud motion that a drawn weapon plays, as X-Ray's `CHudItem::PlayHUDMotion` keeps it. Times are microseconds of loop
/// time.
#[derive(Clone, Debug, PartialEq, Eq, StateSerialize)]
pub struct WeaponMotionPlay {
  #[state(required)]
  pub action: WeaponAction,
  /// Count of rounds loaded that the motion is for; `None` for the motion of any count.
  pub rounds: Option<u16>,
  /// Index of the variant drawn.
  pub variant: u8,
  pub started: u64,
  /// End of the motion. `None` for a loop, which never ends a state.
  pub end: Option<u64>,
  /// State that the motion's end and marks report to (`m_startedMotionState`).
  #[state(required)]
  pub state: WeaponState,
  /// Time of the mark at which a reload loads or a throw lets go, before the motion's end. `None` once passed, or
  /// without a mark.
  pub mark: Option<u64>,
}
