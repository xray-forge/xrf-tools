use std::collections::BTreeSet;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::hud::game_hud_part::GameHudPart;

/// Which parts of the HUD the player hid, none at the start. Presentation's alone, never saved, recorded or sent to the
/// loop. The main thread changes it and fills the overlay by it, the render thread reads it for the hands.
#[derive(Debug, Default)]
pub struct GameHudVisibility {
  hidden: Mutex<BTreeSet<GameHudPart>>,
}

impl GameHudVisibility {
  /// Returns the parts hidden, in console order.
  pub fn get_hidden(&self) -> BTreeSet<GameHudPart> {
    self.lock().clone()
  }

  /// Returns whether `part` is shown.
  pub(crate) fn is_shown(&self, part: GameHudPart) -> bool {
    !self.lock().contains(&part)
  }

  /// Shows every one of `parts` where `is_shown`, else hides them, from the next frame on.
  pub(crate) fn set_shown(&self, parts: &[GameHudPart], is_shown: bool) {
    let mut hidden: MutexGuard<'_, BTreeSet<GameHudPart>> = self.lock();

    for part in parts {
      if is_shown {
        hidden.remove(part);
      } else {
        hidden.insert(*part);
      }
    }
  }

  fn lock(&self) -> MutexGuard<'_, BTreeSet<GameHudPart>> {
    self.hidden.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
