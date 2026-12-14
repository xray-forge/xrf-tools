use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_character::Characters;
use xrf_engine_target::XrayEngine;
use xrf_game_alife::AlifeSettings;
use xrf_game_animation::AnimationConfig;
use xrf_game_attributes::AttributeRegistry;
use xrf_game_ballistics::{BallisticsConfig, BulletMaterials};
use xrf_game_body::HitBoxCache;
use xrf_game_collision::{CreatureShapes, ShellCache};
use xrf_game_death::{BodyReleaseConfig, DeathLootConfig};
use xrf_game_effects::EffectDefinitions;
use xrf_game_graph::{GameGraph, GamePatrols};
use xrf_game_health::{CreatureVisualConfigs, HealthConfigs};
use xrf_game_inventory::{InventoryConfig, ItemConfigs};
use xrf_game_movement::MovementConfig;
use xrf_game_navigation::NavigationConfig;
use xrf_game_objects::StateKeys;
use xrf_game_sound::{MaterialSoundTable, MaterialSoundsConfig};
use xrf_game_vitals::{MetabolismConfig, StaminaConfig};
use xrf_game_weapons::WeaponConfigs;

use crate::host::game_configs::GameConfigs;
use crate::spawn::game_custom_data::GameCustomData;

/// What the game reads from the tree and no step decides, left out of saves and digests: a load reads it again, and
/// any run reads the same. The rule crates keep no state of their own and read their configs here.
pub struct GameStaticData {
  /// How movers fly and walk, and the materials they crash on.
  pub movement: MovementConfig,
  /// What creatures' stamina costs and allows.
  pub stamina: StaminaConfig,
  /// How the actor hungers and sobers.
  pub metabolism: MetabolismConfig,
  /// How owners carry: slots, belt and weights.
  pub inventory: InventoryConfig,
  /// Every item section as the inventory reads it, shared with scripts' objects.
  pub items: Arc<ItemConfigs>,
  /// The hitbox set of every visual a creature has worn, read the first time one is.
  pub hit_boxes: HitBoxCache,
  /// The shell of every visual a prop has stood in, read the first time one is.
  pub shells: ShellCache,
  /// The form each creature section stands in for the player to collide with.
  pub creature_shapes: CreatureShapes,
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
  /// Every attribute creatures have, the built-in ones alone until scripts declare more.
  pub attributes: AttributeRegistry,
  /// Every effect the game knows and what each eatable item puts on.
  pub effects: EffectDefinitions,
  /// The speeds walking creatures' cycles are chosen by and the death motions they draw from.
  pub animation: AnimationConfig,
  /// The spawn's game graph: its levels, vertices and edges, shared with the level loader.
  pub graph: Arc<GameGraph>,
  /// The spawn's patrol paths by name.
  pub patrols: GamePatrols,
  /// Creatures' walking speeds and turn rates.
  pub navigation: NavigationConfig,
  /// A-Life's `[alife]` settings: the switch distances, the objects updated at once and the update interval.
  pub alife: AlifeSettings,
  /// The sounds of each material pair objects meet.
  pub sound_table: Arc<MaterialSoundTable>,
  /// The volumes material sounds play at.
  pub material_sounds: MaterialSoundsConfig,
  /// What a dead stalker's body keeps and what its community drops.
  pub death_loot: DeathLootConfig,
  /// How many corpses lie at once, how long and how near the player they stay.
  pub body_release: BodyReleaseConfig,
  /// Every object's custom data, which death loot and supplies read.
  pub custom_data: GameCustomData,
  /// Every specific character and profile: what a creature made in play is picked as and supplied with, and the
  /// community that names a dead stalker's drops.
  pub characters: Arc<Characters>,
  /// The engine whose rules a character is picked by.
  pub engine: XrayEngine,
}

impl GameStaticData {
  /// The key spaces a save names game data by: the effects and the attributes, whose indexes hold only within one game.
  pub fn get_state_keys(&self) -> StateKeys<'_> {
    StateKeys::default().with(&self.effects).with(&self.attributes)
  }

  /// What a load reads a save's body with: the key spaces, and the hitbox sets its creatures' bodies wear, read as
  /// they are found.
  pub fn get_state_reading(&mut self) -> (StateKeys<'_>, &mut HitBoxCache) {
    (
      StateKeys::default().with(&self.effects).with(&self.attributes),
      &mut self.hit_boxes,
    )
  }
}

impl Debug for GameStaticData {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("GameStaticData")
      .field("movement", &self.movement)
      .field("stamina", &self.stamina)
      .field("inventory", &self.inventory)
      .field("hit_boxes", &self.hit_boxes)
      .field("shells", &self.shells)
      .field("configs", &self.configs.is_some())
      .field("health_visuals", &self.health_visuals.count())
      .field("effects", &self.effects.len())
      .finish_non_exhaustive()
  }
}
