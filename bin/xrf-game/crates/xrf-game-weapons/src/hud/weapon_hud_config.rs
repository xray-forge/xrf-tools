use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_config::{ConfigIssue, ConfigIssues, Severity};

use crate::definition::weapon_hud_definition::WeaponHudDefinition;
use crate::definition::weapon_hud_motions_definition::WeaponHudMotionsDefinition;
use crate::hud::hands_motions::HandsMotions;
use crate::hud::hud_motion::HudMotion;
use crate::hud::hud_motions::HudMotions;
use crate::hud::weapon_action::WeaponAction;
use crate::hud::weapon_fire_point::WeaponFirePoint;
use crate::hud::weapon_hud_placement::WeaponHudPlacement;

/// First-person model of a weapon, its placement and its motions resolved against the hands.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WeaponHudConfig {
  /// Name of the weapon's first-person model.
  pub visual: String,
  pub placement: WeaponHudPlacement,
  pub motions: HudMotions,
  /// Whether the motion of a shot plays out before the weapon idles after a pull.
  pub is_full_shot_motion: bool,
  /// Fire point of the model.
  pub fire_point: Option<WeaponFirePoint>,
}

impl WeaponHudConfig {
  /// File name given to issues of motions. Models are read after the definitions, when their lines are no longer known.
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
    let mut resolve = |path: &str, motions: &WeaponHudMotionsDefinition| -> BTreeMap<WeaponAction, Vec<HudMotion>> {
      Self::resolve(name, path, motions, hands, issues)
    };
    let motions: HudMotions = HudMotions::new(
      resolve("motions", &definition.motions),
      BTreeMap::from([
        (0, resolve("empty_motions", &definition.empty_motions)),
        (1, resolve("last_round_motions", &definition.last_round_motions)),
      ]),
    );

    Self {
      visual: String::from(definition.get_model()),
      placement: definition.placement,
      motions,
      is_full_shot_motion: definition.is_full_shot_motion,
      fire_point: definition.fire_point.clone(),
    }
  }

  /// Creates the warning `message` on the field `key` of the hud `name`.
  pub fn create_warning(name: &str, key: String, message: String) -> ConfigIssue {
    ConfigIssue {
      file: String::from(Self::ISSUE_FILE),
      section: Some(format!("weapon_hud.{name}")),
      key: Some(key),
      message,
      severity: Severity::Warning,
    }
  }

  /// Returns the variants of each of `motions`, the part `path` of the hud `name`, adding an issue for each motion the
  /// hands lack.
  fn resolve(
    name: &str,
    path: &str,
    motions: &WeaponHudMotionsDefinition,
    hands: &HandsMotions,
    issues: &mut ConfigIssues,
  ) -> BTreeMap<WeaponAction, Vec<HudMotion>> {
    let mut resolved: BTreeMap<WeaponAction, Vec<HudMotion>> = BTreeMap::new();

    for given in motions.list_given() {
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
          severity,
          ..Self::create_warning(name, format!("{path}.{}.motion", given.action.get_name()), message)
        });
      }

      resolved.insert(given.action, variants);
    }

    resolved
  }
}
