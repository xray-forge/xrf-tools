use std::sync::Arc;

use xrf_game_config::ConfigReader;

use crate::config::bone_protections::BoneProtections;
use crate::config::hit_immunities::HitImmunities;
use crate::config::least_first_clamp::clamp_least_first;
use crate::hit::hit_kind::HitKind;

/// What an outfit or helmet section gives the hits on its wearer, `CCustomOutfit` and `CHelmet` as `Load` reads them:
/// a protection against each hit kind but bullets, the bone armour bullets meet, the share of its power a stopped
/// bullet keeps, and the immunities its own condition wears by.
#[derive(Clone, Debug, PartialEq)]
pub struct ArmorConfig {
  /// Whether it is a helmet (`CHelmet`), which wears only when it uses condition.
  pub is_helmet: bool,
  /// Taken off a hit's power by kind, by the item's condition (`m_HitTypeProtection`): none against bullets, the burn's
  /// against a light burn, and whole against a second wound, which `Load` leaves at its start.
  protections: [f32; HitKind::ALL.len()],
  /// The share of its power a bullet keeps at least, and all it keeps when the armour stops it (`hit_fraction_actor`).
  pub hit_fraction: f32,
  /// The other formula's two numbers (`fire_wound_param_1`, `fire_wound_param_2`); `None` without both.
  pub fire_wound_params: Option<(f32, f32)>,
  /// Each bone's armour against bullets (`bones_koeff_protection`), none without the section.
  pub bones: Arc<BoneProtections>,
  /// What each hit kind wears its condition by (`immunities_sect`).
  pub immunities: Arc<HitImmunities>,
  /// Whether it has a condition to wear (`use_condition`).
  pub uses_condition: bool,
}

impl Default for ArmorConfig {
  /// An outfit protecting from nothing, as the constructors start, every protection whole but a bullet's.
  fn default() -> Self {
    Self {
      is_helmet: false,
      protections: HitKind::ALL.map(|kind| if kind == HitKind::FireWound { 0.0 } else { 1.0 }),
      hit_fraction: 1.0,
      fire_wound_params: None,
      bones: Arc::default(),
      immunities: Arc::default(),
      uses_condition: true,
    }
  }
}

impl ArmorConfig {
  /// The class a helmet section names.
  const HELMET_CLASS: &'static str = "E_HLMET";

  /// The key naming its bone armour section.
  pub(crate) const BONES_KEY: &'static str = "bones_koeff_protection";

  /// The key naming its immunities section.
  pub(crate) const IMMUNITIES_KEY: &'static str = "immunities_sect";

  /// The key only an outfit or helmet section holds.
  pub(crate) const HIT_FRACTION_KEY: &'static str = "hit_fraction_actor";

  /// Reads an outfit or helmet section as `CCustomOutfit::Load` and `CHelmet::Load` do, with the `bones` and
  /// `immunities` its sections give: each protection and the hit fraction required, the other formula's numbers and
  /// `use_condition` optional.
  pub fn read(
    section: &mut ConfigReader<'_, '_>,
    (bones, immunities): (Arc<BoneProtections>, Arc<HitImmunities>),
  ) -> Self {
    let fallback: Self = Self::default();
    let protections: [f32; HitKind::ALL.len()] = HitKind::ALL.map(|kind| match kind.get_protection_key() {
      Some(key) => section.require_or(key, 0.0),
      None => fallback.get_protection(kind),
    });
    let first: Option<f32> = section.read("fire_wound_param_1");
    let second: Option<f32> = section.read("fire_wound_param_2");

    Self {
      is_helmet: section
        .get_text("class")
        .is_some_and(|class| class.trim() == Self::HELMET_CLASS),
      protections,
      hit_fraction: section.require_or(Self::HIT_FRACTION_KEY, fallback.hit_fraction),
      fire_wound_params: first.zip(second),
      bones,
      immunities,
      uses_condition: section.read_or("use_condition", fallback.uses_condition),
    }
  }

  /// Returns what it takes off `kind`'s power at whole condition.
  pub fn get_protection(&self, kind: HitKind) -> f32 {
    self.protections[kind.get_index()]
  }

  /// Returns the power a hit of `power` and `armor_piercing` keeps through it on `bone` at `condition`, and what it
  /// wears the item's condition by (`HitThroughArmor`). A bullet meets the bone's armour by the condition: through a
  /// bone without armour whole and wearing nothing; else stopped keeping the hit fraction, or past it keeping the share
  /// it passes by over the AP scale, held between the hit fraction and whole. Any other kind loses its protection by
  /// the condition, a tenth of it for a kind but a strike, wound or explosion, never below none.
  pub fn take(
    &self,
    (power, armor_piercing): (f32, f32),
    (kind, bone): (HitKind, Option<&str>),
    condition: f32,
  ) -> (f32, f32) {
    let kept: f32 = if kind == HitKind::FireWound {
      let armor: f32 = self.bones.get_armor(bone);

      if armor <= 0.0 {
        return (power, 0.0);
      }

      power * self.get_bullet_share(armor * condition, armor_piercing)
    } else {
      let share: f32 = if matches!(
        kind,
        HitKind::Strike | HitKind::Wound | HitKind::Wound2 | HitKind::Explosion
      ) {
        1.0
      } else {
        0.1
      };

      (power - self.get_protection(kind) * condition * share).max(0.0)
    };
    let wear: f32 = if self.is_helmet && !self.uses_condition {
      0.0
    } else {
      power * self.immunities.get(kind)
    };

    (kept, wear)
  }

  /// Returns the share of its power a bullet of `armor_piercing` keeps against bone armour `armor` already weighed by
  /// condition, by the other formula when both its numbers are given.
  fn get_bullet_share(&self, armor: f32, armor_piercing: f32) -> f32 {
    match self.fire_wound_params {
      Some((first, second)) if armor_piercing <= armor / second => {
        if armor_piercing <= armor * second {
          self.hit_fraction * first
        } else {
          self.hit_fraction
        }
      }
      Some((first, second)) => {
        let mut share: f32 = (armor_piercing - armor * second) / (armor_piercing * (1.1 - armor * first));

        if armor_piercing / 2.0 > armor / second {
          share /= first;
        }

        clamp_least_first(share, (self.hit_fraction, 1.0))
      }
      None if armor_piercing <= armor => self.hit_fraction,
      None => clamp_least_first(
        (armor_piercing - armor) / (armor_piercing * self.bones.ap_scale),
        (self.hit_fraction, 1.0),
      ),
    }
  }
}
