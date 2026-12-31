use serde::Serialize;
use xrf_collections::BTreeMap;

use crate::hud::hud_motion::HudMotion;
use crate::hud::weapon_action::WeaponAction;
use crate::state::weapon_motion_play::WeaponMotionPlay;

/// Motion variants of a hud by action, resolved against the hands. A play draws one of them.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct HudMotions {
  motions: BTreeMap<WeaponAction, Vec<HudMotion>>,
  /// Motions that differ with a count of rounds loaded.
  by_rounds: BTreeMap<u16, BTreeMap<WeaponAction, Vec<HudMotion>>>,
}

impl HudMotions {
  pub fn new(
    motions: BTreeMap<WeaponAction, Vec<HudMotion>>,
    by_rounds: BTreeMap<u16, BTreeMap<WeaponAction, Vec<HudMotion>>>,
  ) -> Self {
    Self { motions, by_rounds }
  }

  /// Finds the first of `actions` that the hud has a motion for with `rounds` loaded, with the count that the motion is
  /// for, `None` for one of any count.
  ///
  /// A motion for that count goes before any other, so the last shot shows even where an aimed one has no motion for
  /// it.
  pub fn find(&self, actions: &[WeaponAction], rounds: u16) -> Option<(WeaponAction, Option<u16>)> {
    [Some(rounds), None].into_iter().find_map(|rounds| {
      let motions: &BTreeMap<WeaponAction, Vec<HudMotion>> = self.get_motions(rounds)?;

      actions
        .iter()
        .find(|action| motions.contains_key(action))
        .map(|action| (*action, rounds))
    })
  }

  /// Returns the variants of `action` for the count `rounds`, or for any count without one. The list is empty for an
  /// action without a motion of its own there, or one whose motions the hands lack.
  pub fn get_variants(&self, action: WeaponAction, rounds: Option<u16>) -> &[HudMotion] {
    self
      .get_motions(rounds)
      .and_then(|motions| motions.get(&action))
      .map_or(&[], Vec::as_slice)
  }

  /// Returns whether the hud still has what `play` plays, which was picked from this hud or another one.
  pub(crate) fn has_play(&self, play: &WeaponMotionPlay) -> bool {
    self
      .get_motions(play.rounds)
      .and_then(|motions| motions.get(&play.action))
      .is_some_and(|variants| variants.is_empty() || usize::from(play.variant) < variants.len())
  }

  fn get_motions(&self, rounds: Option<u16>) -> Option<&BTreeMap<WeaponAction, Vec<HudMotion>>> {
    match rounds {
      Some(rounds) => self.by_rounds.get(&rounds),
      None => Some(&self.motions),
    }
  }
}
