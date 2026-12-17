use xrf_game_config::ConfigReader;
use xrf_game_contract::Difficulty;

use crate::config::weapon_pdm::WeaponPdm;

/// How a firearm's bullets fly and hit, `CShootingObject::LoadFireParams` and `CWeapon::Load`: its base dispersion and
/// how wear widens it, its hit power by difficulty, impulse, range and bullet speed, the crosshair's ease, the factor
/// on its rounds' piercing, the chance one meeting the player hits it, and how it scales its holder's dispersion.
#[derive(Clone, Debug, PartialEq)]
pub struct WeaponBallistics {
  /// Radians (`fire_dispersion_base`, read in degrees).
  pub dispersion_base: f32,
  /// How much more it disperses fully worn (`fire_dispersion_condition_factor`).
  pub dispersion_condition_factor: f32,
  /// Hit power for the novice, stalker, veteran and master (`hit_power`, master first, each missing difficulty taking
  /// the master's).
  pub hit_powers: [f32; 4],
  /// `hit_impulse`.
  pub hit_impulse: f32,
  /// Metres a bullet flies at most (`fire_distance`).
  pub fire_distance: f32,
  /// Metres a second (`bullet_speed`).
  pub bullet_speed: f32,
  /// Seconds a whole radian of the holder's dispersion takes to ease in (`crosshair_inertion`, else 5.91).
  pub crosshair_inertion: f32,
  /// On its rounds' armour piercing (`ap_modifier`, else 1).
  pub armor_piercing_factor: f32,
  /// Chance, from 0 to 1, that a round meeting the player from afar hits it (`hit_probability_gd_novice`, else 1).
  /// X-Ray reads one for each difficulty and answers the novice's at every one (`CWeapon::hit_probability`).
  pub hit_probability: f32,
  pub pdm: WeaponPdm,
}

impl Default for WeaponBallistics {
  fn default() -> Self {
    Self {
      dispersion_base: 0.0,
      dispersion_condition_factor: 0.0,
      hit_powers: [0.0; 4],
      hit_impulse: 0.0,
      fire_distance: 0.0,
      bullet_speed: 0.0,
      crosshair_inertion: Self::DEFAULT_CROSSHAIR_INERTION,
      armor_piercing_factor: 1.0,
      hit_probability: 1.0,
      pdm: WeaponPdm::default(),
    }
  }
}

impl WeaponBallistics {
  /// `CFireDispertionController::default_inertion`.
  pub const DEFAULT_CROSSHAIR_INERTION: f32 = 5.91;

  /// Reads the keys as X-Ray's classes do, those they read unconditionally issues when missing.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    Self {
      dispersion_base: section.require_or::<f32>("fire_dispersion_base", 0.0).to_radians(),
      dispersion_condition_factor: section.require_or("fire_dispersion_condition_factor", 0.0),
      hit_powers: Self::read_hit_powers(section),
      hit_impulse: section.require_or("hit_impulse", 0.0),
      fire_distance: section.require_or("fire_distance", 0.0),
      bullet_speed: section.require_or("bullet_speed", 0.0),
      crosshair_inertion: section.read_or("crosshair_inertion", Self::DEFAULT_CROSSHAIR_INERTION),
      armor_piercing_factor: section.read_or("ap_modifier", 1.0),
      hit_probability: section.read_or("hit_probability_gd_novice", 1.0),
      pdm: WeaponPdm::read(section),
    }
  }

  /// The hit power `difficulty` fires with.
  pub fn get_hit_power(&self, difficulty: Difficulty) -> f32 {
    self.hit_powers[difficulty.get_index()]
  }

  /// `hit_power` as `atof` reads its comma items: the master's first, then the veteran's, stalker's and novice's, each
  /// missing one the master's.
  fn read_hit_powers(section: &mut ConfigReader<'_, '_>) -> [f32; 4] {
    let Some(text): Option<&str> = section.get_text("hit_power") else {
      section.push_key("hit_power", "missing: give the master's hit power first");

      return [0.0; 4];
    };
    let items: Vec<f32> = text
      .split(',')
      .map(|item| item.trim().parse::<f32>().unwrap_or(0.0))
      .collect();
    let master: f32 = items.first().copied().unwrap_or(0.0);
    let item = |index: usize| items.get(index).copied().unwrap_or(master);

    [item(3), item(2), item(1), master]
  }
}
