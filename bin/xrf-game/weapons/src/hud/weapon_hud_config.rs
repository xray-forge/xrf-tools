use std::collections::BTreeMap;

use xrf_game_config::ConfigReader;
use xrf_math::glam::Vec3;

use crate::hud::hands_motions::HandsMotions;
use crate::hud::hud_motion::HudMotion;
use crate::hud::hud_motion_alias::HudMotionAlias;
use crate::hud::hud_motions::HudMotions;
use crate::hud::weapon_fire_point::WeaponFirePoint;
use crate::hud::weapon_hud_placement::WeaponHudPlacement;

/// A weapon's hud section: its first-person model, where it and the hands stand, and the motions it names by alias,
/// resolved against the hands.
#[derive(Clone, Debug, PartialEq)]
pub struct WeaponHudConfig {
  /// The weapon's first-person model (`item_visual`).
  pub item_visual: Option<String>,
  pub placement: WeaponHudPlacement,
  pub motions: HudMotions,
  /// Whether a shot's motion plays out before the weapon idles once the queue stops (`rpm_anim_fix`).
  pub is_full_shot_motion: bool,
  /// Where its model fires from; `None` where it names no `fire_bone`, as X-Ray then keeps none.
  pub fire_point: Option<WeaponFirePoint>,
}

impl WeaponHudConfig {
  const MOTION_PREFIX: &'static str = "anm_";

  /// The bone a `fire_bone` line naming none fires from.
  const FIRE_BONE: &'static str = "wpn_body";

  /// Reads a hud section, timing each `anm_*` line by `hands`; a line naming nothing is an issue.
  pub fn read(section: &mut ConfigReader<'_, '_>, hands: &HandsMotions) -> Self {
    let mut motions: BTreeMap<String, Vec<HudMotion>> = BTreeMap::new();

    for key in section.get_keys() {
      if !key.starts_with(Self::MOTION_PREFIX) {
        continue;
      }

      match section.get_text(key).and_then(HudMotionAlias::parse) {
        Some(alias) => {
          motions.insert(String::from(key), hands.resolve(&alias));
        }
        None => section.push_key(key, "names no motion"),
      }
    }

    Self {
      item_visual: section.read("item_visual"),
      placement: WeaponHudPlacement::read(section),
      motions: HudMotions::new(motions),
      is_full_shot_motion: section.read_or("rpm_anim_fix", true),
      fire_point: section.has("fire_bone").then(|| WeaponFirePoint {
        bone: section.read_or("fire_bone", String::from(Self::FIRE_BONE)),
        offset: section.require_or("fire_point", Vec3::ZERO),
      }),
    }
  }
}
