use xrf_game_config::ConfigReader;

/// What a round of an ammo section does to a shot, `CCartridge::Load`'s `param_s`: the factors on the weapon's
/// distance, dispersion, view climb, hit, impulse and bullet speed, its armour piercing, the pellets it fires, the wear
/// it adds, whether it may ricochet, and whether an unlimited holder loads it from nothing.
#[derive(Clone, Debug, PartialEq)]
pub struct AmmoConfig {
  /// On the weapon's `fire_distance` (`k_dist`).
  pub distance_factor: f32,
  /// On the weapon's dispersion (`k_disp`).
  pub dispersion_factor: f32,
  /// On the climb of the view a shot gives (`k_cam_dispersion`, else 1).
  pub camera_dispersion_factor: f32,
  /// On the weapon's hit power (`k_hit`).
  pub hit_factor: f32,
  /// On the weapon's hit impulse (`k_impulse`).
  pub impulse_factor: f32,
  /// On the weapon's bullet speed (`k_bullet_speed`, else 1).
  pub speed_factor: f32,
  /// Against a material's shoot factor (`k_ap`), before the weapon's `ap_modifier`.
  pub armor_piercing: f32,
  /// Bullets a round fires (`buck_shot`).
  pub pellets: u32,
  /// The wear a round adds to a shot (`impair`).
  pub impair: f32,
  /// Whether its bullets may ricochet (`allow_ricochet`, else yes).
  pub is_ricochet_allowed: bool,
  /// Whether a holder with unlimited ammo loads it from nothing (`can_be_unlimited`, else yes).
  pub can_be_unlimited: bool,
}

impl Default for AmmoConfig {
  /// A round changing nothing: every factor 1, one bullet, no piercing, ricochets allowed, loadable from nothing.
  fn default() -> Self {
    Self {
      distance_factor: 1.0,
      dispersion_factor: 1.0,
      camera_dispersion_factor: 1.0,
      hit_factor: 1.0,
      impulse_factor: 1.0,
      speed_factor: 1.0,
      armor_piercing: 0.0,
      pellets: 1,
      impair: 1.0,
      is_ricochet_allowed: true,
      can_be_unlimited: true,
    }
  }
}

impl AmmoConfig {
  /// Reads an ammo section as `CCartridge::Load` does, keys it reads unconditionally issues when missing.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let fallback: Self = Self::default();

    Self {
      distance_factor: section.require_or("k_dist", fallback.distance_factor),
      dispersion_factor: section.require_or("k_disp", fallback.dispersion_factor),
      camera_dispersion_factor: section.read_or("k_cam_dispersion", fallback.camera_dispersion_factor),
      hit_factor: section.require_or("k_hit", fallback.hit_factor),
      impulse_factor: section.require_or("k_impulse", fallback.impulse_factor),
      speed_factor: section.read_or("k_bullet_speed", fallback.speed_factor),
      armor_piercing: section.require_or("k_ap", fallback.armor_piercing),
      pellets: u32::try_from(section.require_or::<i32>("buck_shot", 1)).unwrap_or(0),
      impair: section.require_or("impair", fallback.impair),
      is_ricochet_allowed: section.read_or("allow_ricochet", true),
      can_be_unlimited: section.read_or("can_be_unlimited", true),
    }
  }
}
