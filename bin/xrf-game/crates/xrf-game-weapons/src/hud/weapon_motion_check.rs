use xrf_collections::BTreeSet;
use xrf_game_config::ConfigIssues;

use crate::definition::weapon_hud_definition::WeaponHudDefinition;
use crate::definition::weapon_hud_motion::WeaponHudMotion;
use crate::hud::hands_motion::HandsMotion;
use crate::hud::hands_motions::HandsMotions;
use crate::hud::hud_motion::HudMotion;
use crate::hud::item_motions::ItemMotions;
use crate::hud::weapon_hud_config::WeaponHudConfig;

/// Check that a weapon's first-person model has the motions its hud pairs with those of the hands, and that none of
/// them is cut short. A running game reports neither.
pub struct WeaponMotionCheck<'a> {
  /// Name of the hud.
  pub hud: &'a str,
  pub hands: &'a HandsMotions,
  pub item: &'a ItemMotions,
  pub issues: &'a mut ConfigIssues,
}

impl WeaponMotionCheck<'_> {
  /// Seconds that a weapon's motion may play past the hands' one. Both are often sampled a frame apart, 1/30 s.
  const TOLERANCE: f32 = 0.05;

  /// Adds a warning for each motion of `definition` that the model lacks, and for each that the end of its state cuts.
  ///
  /// A model without motions stands still, so only the motions it is said to have are missing there.
  pub fn run(mut self, definition: &WeaponHudDefinition) {
    for (path, motions) in [
      ("motions", &definition.motions),
      ("empty_motions", &definition.empty_motions),
      ("last_round_motions", &definition.last_round_motions),
    ] {
      for given in motions.list_given() {
        self.check(path, &given);
      }
    }
  }

  /// Checks the motions that `given`, of the part `path` of the hud, plays.
  fn check(&mut self, path: &str, given: &WeaponHudMotion<'_>) {
    // Without the hands' motion another one plays, which is an issue of its own.
    if self.hands.get(&given.motion.motion).is_none() || (self.item.is_empty() && given.motion.item_motion.is_none()) {
      return;
    }

    let messages: BTreeSet<String> = self
      .hands
      .resolve(given.motion)
      .iter()
      .filter_map(|variant| self.describe(variant))
      .collect();

    for message in messages {
      self.issues.push(WeaponHudConfig::create_warning(
        self.hud,
        format!("{path}.{}.item_motion", given.action.get_name()),
        message,
      ));
    }
  }

  /// Describes what is wrong with the weapon's motion of `variant`; `None` when it plays to its end.
  fn describe(&self, variant: &HudMotion) -> Option<String> {
    let HudMotion {
      motion, item_motion, ..
    } = variant;

    if !self.item.has(item_motion) {
      let instead: String = if self.item.has(HudMotion::ITEM_FALLBACK) {
        format!("'{}' plays", HudMotion::ITEM_FALLBACK)
      } else {
        String::from("the one before it stays")
      };

      return Some(format!("'{item_motion}' is no motion of the weapon's model: {instead}"));
    }

    let hands: &HandsMotion = self.hands.get(motion)?;
    let late: f32 = (self.item.find_end(item_motion)? - hands.find_end()?) / variant.speed;

    (late > Self::TOLERANCE)
      .then(|| format!("'{item_motion}' ends {late:.2} s after '{motion}' of the hands, which cuts its end"))
  }
}
