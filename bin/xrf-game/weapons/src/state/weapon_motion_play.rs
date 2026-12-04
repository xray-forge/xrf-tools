use xrf_game_objects::{StateDigest, StateHasher};

use crate::state::weapon_state::WeaponState;

/// The hud motion a drawn weapon plays, as `CHudItem::PlayHUDMotion` keeps it: the alias and the variant drawn, when it
/// started, and when and as which state it ends. Times are microseconds of loop time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeaponMotionPlay {
  /// The hud section's `anm_*` alias.
  pub alias: String,
  /// The variant drawn among the alias's motions.
  pub variant: u8,
  pub started: u64,
  /// When it ends; `None` for a loop, which never ends a state.
  pub end: Option<u64>,
  /// The state its end and marks report to (`m_startedMotionState`).
  pub state: WeaponState,
  /// When its reload mark opens, once and only before its end; `None` once passed or for none.
  pub mark: Option<u64>,
}

impl StateDigest for WeaponMotionPlay {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      alias,
      variant,
      started,
      end,
      state,
      mark,
    } = self;

    alias.digest(hasher);
    variant.digest(hasher);
    started.digest(hasher);
    end.digest(hasher);
    state.digest(hasher);
    mark.digest(hasher);
  }
}
