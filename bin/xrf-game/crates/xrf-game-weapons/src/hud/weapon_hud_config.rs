use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_config::{ConfigIssue, ConfigIssues, Severity};

use crate::definition::weapon_hud_definition::WeaponHudDefinition;
use crate::hud::hands_motions::HandsMotions;
use crate::hud::hud_motion::HudMotion;
use crate::hud::hud_motions::HudMotions;
use crate::hud::weapon_fire_point::WeaponFirePoint;
use crate::hud::weapon_hud_placement::WeaponHudPlacement;

/// A weapon's first-person model, where it and the hands stand, and its motions, resolved against the hands.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WeaponHudConfig {
  /// The weapon's first-person model.
  pub visual: String,
  pub placement: WeaponHudPlacement,
  pub motions: HudMotions,
  /// Whether a shot's motion plays out before the weapon idles once the queue stops.
  pub is_full_shot_motion: bool,
  /// Where its model fires from.
  pub fire_point: Option<WeaponFirePoint>,
}

impl WeaponHudConfig {
  /// What an issue of a motion names as its file: the hands are read after the definitions, whose lines are gone.
  const ISSUE_FILE: &'static str = "definitions";

  /// Makes the hud `definition` named `name` defines, timing each motion by `hands`. A motion the hands do not play is
  /// an issue in `issues`: the fallback plays for it, and nothing where the hands lack that too.
  pub fn of_definition(
    name: &str,
    definition: &WeaponHudDefinition,
    hands: &HandsMotions,
    issues: &mut ConfigIssues,
  ) -> Self {
    let mut motions: BTreeMap<String, Vec<HudMotion>> = BTreeMap::new();

    for given in definition.motions.list_given() {
      let variants: Vec<HudMotion> = hands.resolve(given.motion);
      let base: &str = &given.motion.motion;

      // Hands that play nothing did not read, which is an issue of its own.
      if !hands.is_empty() && hands.get(base).is_none() {
        let missing: String = format!("'{base}' is no motion the hands play");
        let (message, severity): (String, Severity) = match variants.first() {
          Some(fallback) => (format!("{missing}: '{}' plays", fallback.motion), Severity::Warning),
          None => (missing, Severity::Failure),
        };

        issues.push(ConfigIssue {
          file: String::from(Self::ISSUE_FILE),
          section: Some(format!("weapon_hud.{name}")),
          key: Some(format!("motions.{}.motion", given.field)),
          message,
          severity,
        });
      }

      motions.insert(String::from(given.alias), variants);
    }

    Self {
      visual: definition.visual.clone(),
      placement: definition.placement,
      motions: HudMotions::new(motions),
      is_full_shot_motion: definition.is_full_shot_motion,
      fire_point: definition.fire_point.clone(),
    }
  }
}
