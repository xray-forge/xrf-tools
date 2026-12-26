use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_config::{ConfigIssue, ConfigIssues, Severity};

use crate::definition::weapon_hud_definition::WeaponHudDefinition;
use crate::hud::hands_motions::HandsMotions;
use crate::hud::hud_motion::HudMotion;
use crate::hud::hud_motions::HudMotions;
use crate::hud::weapon_fire_point::WeaponFirePoint;
use crate::hud::weapon_hud_placement::WeaponHudPlacement;

/// First-person model of a weapon, its placement and its motions resolved against the hands.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WeaponHudConfig {
  /// First-person model of the weapon.
  pub visual: String,
  pub placement: WeaponHudPlacement,
  pub motions: HudMotions,
  /// Whether the motion of a shot plays out before the weapon idles after a pull.
  pub is_full_shot_motion: bool,
  /// Fire point of the model.
  pub fire_point: Option<WeaponFirePoint>,
}

impl WeaponHudConfig {
  /// File name given to motion issues. The hands are read after the definitions, when their lines are no longer known.
  const ISSUE_FILE: &'static str = "definitions";

  /// Creates the hud named `name` from its definition, with each motion timed by `hands`.
  ///
  /// A motion the hands lack adds an issue. The fallback motion plays instead, or nothing where the hands lack that
  /// too.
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

      // Hands without motions failed to read and have an issue already.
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
