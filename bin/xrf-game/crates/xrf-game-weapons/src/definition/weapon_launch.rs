use serde::Serialize;
use xrf_game_definition::Definition;

/// How a weapon launches the projectiles that its rounds name.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct WeaponLaunch {
  /// Speed at the muzzle.
  #[field(min = 0, max = 1000, unit = "metres a second")]
  pub speed: f32,
  /// Whether the weapon, while aimed, is raised by itself so that the projectile comes down where the holder looks.
  /// It has no effect on a projectile with an engine.
  #[field(default = false)]
  pub is_drop_compensated: bool,
}
