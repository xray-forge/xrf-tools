use xrf_game_archive::Archived;

use crate::state::weapon_state::WeaponState;

/// The hud motion a drawn weapon plays, as `CHudItem::PlayHUDMotion` keeps it: the alias and the variant drawn, when it
/// started, and when and as which state it ends. Times are microseconds of loop time.
#[derive(Clone, Debug, PartialEq, Eq, Archived)]
pub struct WeaponMotionPlay {
  /// What plays it, by the `anm_*` key X-Ray names it by in a hud section.
  pub alias: String,
  /// The variant drawn among the alias's motions.
  pub variant: u8,
  pub started: u64,
  /// When it ends; `None` for a loop, which never ends a state.
  pub end: Option<u64>,
  /// The state its end and marks report to (`m_startedMotionState`).
  #[archived(required)]
  pub state: WeaponState,
  /// When its reload mark opens, once and only before its end; `None` once passed or for none.
  pub mark: Option<u64>,
}
