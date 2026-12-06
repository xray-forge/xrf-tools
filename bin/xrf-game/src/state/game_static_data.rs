use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_game_ballistics::{BallisticsConfig, BulletMaterials};
use xrf_game_body::HitBoxCache;
use xrf_game_health::{CreatureVisualConfigs, HealthConfigs};
use xrf_game_weapons::WeaponConfigs;

use crate::host::game_configs::GameConfigs;

/// What the game reads from the tree and no step decides, left out of saves and digests: a load reads it again, and
/// any run reads the same. The rule crates keep no state of their own and read their configs here.
pub struct GameStaticData {
  /// The hitbox set of every visual a creature has worn, read the first time one is.
  pub hit_boxes: HitBoxCache,
  /// The tree's configs, which a visual's user data resolves against; `None` for a game opened over no tree, whose
  /// visuals then change no hit.
  pub configs: Option<Arc<GameConfigs>>,
  /// Every firearm section, ammo type and HUD, shared with the player's HUD.
  pub weapons: Arc<WeaponConfigs>,
  /// The bullets' flight numbers.
  pub ballistics: BallisticsConfig,
  /// The level's materials as bullets meet them.
  pub bullet_materials: BulletMaterials,
  /// What each creature section gives its hits and condition.
  pub health: HealthConfigs,
  /// What each visual a creature has worn gives its hits, read the first time one is.
  pub health_visuals: CreatureVisualConfigs,
}

impl Debug for GameStaticData {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("GameStaticData")
      .field("hit_boxes", &self.hit_boxes)
      .field("configs", &self.configs.is_some())
      .field("health_visuals", &self.health_visuals.count())
      .finish_non_exhaustive()
  }
}
