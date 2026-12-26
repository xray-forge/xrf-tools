use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use serde::Serialize;
use xrf_character::Characters;
use xrf_collections::BTreeMap;
use xrf_engine_target::XrayEngine;
use xrf_game_alife::AlifeSettings;
use xrf_game_animation::AnimationConfig;
use xrf_game_archive::StateKeys;
use xrf_game_attributes::AttributeRegistry;
use xrf_game_ballistics::{BallisticsConfig, BlastConfigs, BulletMaterials};
use xrf_game_behaviour::{CreatureAttackDefinition, CreaturePerceptionDefinition, CreatureStaggerDefinition};
use xrf_game_collision::{CreatureShape, CreatureShapes};
use xrf_game_config::ConfigSource;
use xrf_game_death::{BodyReleaseConfig, DeathLootConfig};
use xrf_game_effects::EffectDefinitions;
use xrf_game_graph::{GameGraph, GamePatrols};
use xrf_game_health::HealthConfigs;
use xrf_game_inventory::{InventoryConfig, ItemDefinitions};
use xrf_game_movement::{BodyBuild, MovementConfig};
use xrf_game_navigation::NavigationConfig;
use xrf_game_sound::{MaterialSoundTable, MaterialSoundsConfig};
use xrf_game_vitals::{MetabolismConfig, StaminaConfig};
use xrf_game_weapons::WeaponConfigs;
use xrf_physics::CharacterControllerSettings;

/// The configs the game reads from the tree at its start, left out of saves and digests: a load reads them again, and
/// any run reads the same. The state holds them behind an `Arc`, shared with its save context, so no step writes them;
/// what play reads as it first asks sits in `GameCaches`. The rule crates keep no state of their own and read their
/// configs here.
///
/// It serializes as every value read from the tree's configs, definitions and materials, each table under its field: a
/// new one is written with them unless it is skipped.
#[derive(Serialize)]
pub struct GameStaticData {
  /// How movers fly and walk, and the materials they crash on.
  pub(crate) movement: MovementConfig,
  /// What creatures' stamina costs and allows.
  pub stamina: StaminaConfig,
  /// How the actor hungers and sobers.
  pub(crate) metabolism: MetabolismConfig,
  /// How owners carry: slots, belt and weights.
  pub(crate) inventory: InventoryConfig,
  /// Every item section as the inventory reads it, shared with scripts' objects.
  pub items: Arc<ItemDefinitions>,
  /// The form each creature stands in for others to collide with.
  pub creature_shapes: Arc<CreatureShapes>,
  /// The run's configs, which a visual's user data resolves against and a spawn reads its section from; `None` for a
  /// game opened over none, whose visuals then change no hit and which spawns nothing.
  #[serde(skip)]
  pub(crate) configs: Option<Arc<dyn ConfigSource>>,
  /// Every firearm section, ammo type and HUD, shared with the player's HUD.
  pub weapons: Arc<WeaponConfigs>,
  /// The bullets' flight numbers.
  pub(crate) ballistics: BallisticsConfig,
  /// The level's materials as bullets meet them.
  pub(crate) bullet_materials: BulletMaterials,
  /// How each exploding section blasts.
  pub(crate) blasts: BlastConfigs,
  /// How creatures attack with their bodies, by section.
  pub(crate) monster_attacks: Arc<BTreeMap<String, Arc<CreatureAttackDefinition>>>,
  /// How hits wear creatures down until they stagger, by section.
  pub staggers: Arc<BTreeMap<String, Arc<CreatureStaggerDefinition>>>,
  /// What each creature section gives its hits and condition.
  pub health: HealthConfigs,
  /// What each creature notices and remembers.
  pub(crate) perception: Arc<BTreeMap<String, Arc<CreaturePerceptionDefinition>>>,
  /// Every attribute creatures have, the built-in ones alone until scripts declare more.
  #[serde(skip)]
  pub attributes: AttributeRegistry,
  /// Every effect the game knows.
  pub effects: EffectDefinitions,
  /// The speeds walking creatures' cycles are chosen by and the death motions they draw from.
  pub(crate) animation: AnimationConfig,
  /// The spawn's game graph: its levels, vertices and edges, shared with the level loader.
  #[serde(skip)]
  pub graph: Arc<GameGraph>,
  /// The spawn's patrol paths by name.
  #[serde(skip)]
  pub patrols: GamePatrols,
  /// Creatures' walking speeds and turn rates.
  pub(crate) navigation: NavigationConfig,
  /// A-Life's `[alife]` settings: the switch distances, the objects updated at once and the update interval.
  pub alife: AlifeSettings,
  /// The sounds of each material pair objects meet.
  pub(crate) sound_table: Arc<MaterialSoundTable>,
  /// The volumes material sounds play at.
  pub(crate) material_sounds: MaterialSoundsConfig,
  /// What a dead stalker's body keeps and what its community drops.
  pub(crate) death_loot: DeathLootConfig,
  /// How many corpses lie at once, how long and how near the player they stay.
  pub(crate) body_release: BodyReleaseConfig,
  /// Every specific character and profile: what a creature made in play is picked as and supplied with, and the
  /// community that names a dead stalker's drops.
  pub(crate) characters: Arc<Characters>,
  /// The engine whose rules a character is picked by.
  #[serde(skip)]
  pub(crate) engine: XrayEngine,
}

impl GameStaticData {
  /// The key spaces a save names game data by: the effects and the attributes, whose indexes hold only within one game.
  pub fn get_state_keys(&self) -> StateKeys<'_> {
    StateKeys::default().with(&self.effects).with(&self.attributes)
  }

  /// Returns how blows move the bodies of creatures of `section`, a man's for one of no form.
  pub(crate) fn get_build(&self, section: &str) -> BodyBuild {
    self.creature_shapes.find(section).map_or_else(
      || BodyBuild {
        mass: CharacterControllerSettings::default().mass,
        knockdown_speed: CreatureShape::KNOCKDOWN_SPEED,
        fatal_factor: CreatureShape::FATAL_FACTOR,
      },
      |shape| BodyBuild {
        mass: shape.mass,
        knockdown_speed: shape.knockdown_speed,
        fatal_factor: shape.fatal_factor,
      },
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
      .field("configs", &self.configs.is_some())
      .field("effects", &self.effects.len())
      .finish_non_exhaustive()
  }
}
