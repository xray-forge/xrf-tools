use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use serde::Serialize;
use xrf_character::Characters;
use xrf_collections::BTreeMap;
use xrf_engine_target::XrayEngine;
use xrf_game_alife::AlifeSettings;
use xrf_game_animation::AnimationConfig;
use xrf_game_attributes::AttributeRegistry;
use xrf_game_ballistics::{BallisticsConfig, BulletMaterials, ExplosionDefinitions, ProjectileDefinitions};
use xrf_game_behaviour::{CreatureAttackDefinition, CreaturePerceptionDefinition, CreatureStaggerDefinition};
use xrf_game_collision::{CreatureShape, CreatureShapes};
use xrf_game_config::ConfigSource;
use xrf_game_contract::{BodyZones, CreatureTypes};
use xrf_game_death::{BodyReleaseConfig, DeathLootConfig, LootCountsDefinitions};
use xrf_game_effects::EffectDefinitions;
use xrf_game_facts::FactDefinitions;
use xrf_game_graph::WorldGraph;
use xrf_game_health::HealthConfigs;
use xrf_game_inventory::{Inventory, InventoryConfig, InventoryMut, InventoryStores, ItemDefinitions};
use xrf_game_movement::{BodyBuild, MovementConfig};
use xrf_game_navigation::NavigationConfig;
use xrf_game_objects::EntityName;
use xrf_game_relations::{CreatureSpecies, RelationDefinitions};
use xrf_game_script::{EventDefinitions, LogicDefinitions, RuleDefinitions, StateMachineDefinitions};
use xrf_game_serialization::StateKeys;
use xrf_game_sound::{MaterialSoundTable, MaterialSoundsConfig};
use xrf_game_vitals::{MetabolismConfig, StaminaConfig};
use xrf_game_weapons::WeaponConfigs;
use xrf_physics::CharacterControllerSettings;

use crate::damage::damage_type_definitions::DamageTypeDefinitions;
use crate::difficulty::difficulty_choice::DifficultyChoice;
use crate::difficulty::difficulty_definitions::DifficultyDefinitions;
use crate::difficulty::difficulty_error::DifficultyError;
use crate::difficulty::difficulty_values::DifficultyValues;
use crate::spawn::entity::game_entities::GameEntities;
use crate::spawn::placement::placement_lights::PlacementLights;

/// Configs the game reads from the tree at its start, left out of saves and digests because a load reads them again.
///
/// The state shares them with its save context through an `Arc`, so no step writes them; data read on demand is in
/// `GameCaches`. The rule crates keep no state and read their configs here.
///
/// It serializes every value read from configs, definitions and materials, each table under its field, except those
/// marked `skip`.
#[derive(Serialize)]
pub struct GameStaticData {
  /// Settings of flying and walking, and the materials movers crash on.
  pub(crate) movement: MovementConfig,
  /// Costs and limits of creatures' stamina.
  pub stamina: StaminaConfig,
  /// Hunger and sobering of the actor.
  pub(crate) metabolism: MetabolismConfig,
  /// Slots, inventories of creatures and loadouts.
  pub(crate) inventory: InventoryConfig,
  /// Items as the inventory reads them, shared with scripts' objects.
  pub items: Arc<ItemDefinitions>,
  /// Type of each creature, by entity.
  pub creature_types: Arc<CreatureTypes>,
  /// Shape of each creature for collisions.
  pub creature_shapes: Arc<CreatureShapes>,
  /// Entities by name: the solid props, the smart terrains and how A-Life treats each.
  pub entities: Arc<GameEntities>,
  /// Lights that the objects of the whole world give; a level's contents have those of its own. They are only drawn.
  #[serde(skip)]
  pub(crate) lights: Arc<PlacementLights>,
  /// Configs of the run, used by spawns. `None` for a game opened without them, which spawns nothing.
  #[serde(skip)]
  pub(crate) configs: Option<Arc<dyn ConfigSource>>,
  /// Firearms, ammo types and HUDs, shared with the player's HUD.
  pub weapons: Arc<WeaponConfigs>,
  /// Flight settings of bullets.
  pub(crate) ballistics: BallisticsConfig,
  /// Materials of the level as bullets meet them.
  pub(crate) bullet_materials: BulletMaterials,
  /// Explosion of each entity that has one.
  pub explosions: Arc<ExplosionDefinitions>,
  /// Flight of each entity that can be thrown or launched.
  pub projectiles: Arc<ProjectileDefinitions>,
  /// Body attacks of creatures, by entity.
  pub(crate) monster_attacks: Arc<BTreeMap<EntityName, Arc<CreatureAttackDefinition>>>,
  /// Stagger settings of creatures, by entity.
  pub staggers: Arc<BTreeMap<EntityName, Arc<CreatureStaggerDefinition>>>,
  /// Health settings of each creature, by entity: its hits and condition.
  pub health: HealthConfigs,
  /// Senses and memory of each creature.
  pub(crate) perception: Arc<BTreeMap<EntityName, Arc<CreaturePerceptionDefinition>>>,
  /// Attributes: the built-in ones, those of the damage types and those of firearms.
  #[serde(skip)]
  pub attributes: AttributeRegistry,
  /// Effects known to the game.
  pub effects: EffectDefinitions,
  /// Facts known to the game; its progress keeps their values.
  pub facts: Arc<FactDefinitions>,
  /// Events that the world's logic can wait for.
  pub events: Arc<EventDefinitions>,
  /// Rules of the world's logic; the progress keeps which have run.
  pub world_rules: Arc<RuleDefinitions>,
  /// State machines of the world's logic; the progress keeps the state of each.
  pub state_machines: Arc<StateMachineDefinitions>,
  /// Speeds that choose walking creatures' cycles, and the death motions to draw from.
  pub(crate) animation: AnimationConfig,
  /// Graph of the world, shared with the level loader.
  #[serde(skip)]
  pub graph: Arc<WorldGraph>,
  /// Walking speeds and turn rates of creatures.
  pub(crate) navigation: NavigationConfig,
  /// A-Life's `[alife]` settings: the switch distances, the objects updated at once and the update interval.
  pub alife: AlifeSettings,
  /// Sounds of each pair of materials.
  pub(crate) sound_table: Arc<MaterialSoundTable>,
  /// Volumes of material sounds.
  pub(crate) material_sounds: MaterialSoundsConfig,
  /// Items a dead stalker's body keeps and items its community drops.
  pub(crate) death_loot: DeathLootConfig,
  /// Counts of what the dead drop.
  pub(crate) loot_counts: Arc<LootCountsDefinitions>,
  /// Zones of a body, by which the tools name the bone of a hit.
  pub body_zones: Arc<BodyZones>,
  /// Damage types known to the game.
  pub damage_types: Arc<DamageTypeDefinitions>,
  /// Regard of factions and species for each other.
  pub relations: Arc<RelationDefinitions>,
  /// Species of each creature, by entity.
  pub creature_species: Arc<CreatureSpecies>,
  /// Difficulties known to the game; its rules keep what is chosen of each.
  pub difficulties: Arc<DifficultyDefinitions>,
  /// Cap on corpses, and how long and how near the player they stay.
  pub(crate) body_release: BodyReleaseConfig,
  /// Specific characters and profiles, used to make creatures in play and to find a dead stalker's community.
  pub(crate) characters: Arc<Characters>,
  /// Engine whose rules pick characters.
  #[serde(skip)]
  pub(crate) engine: XrayEngine,
}

impl GameStaticData {
  /// Returns the key spaces a save names game data by: slots, effects, attributes, damage types, factions, facts,
  /// events, rules, state machines and levels, whose indexes are valid only within one game.
  pub fn get_state_keys(&self) -> StateKeys<'_> {
    StateKeys::default()
      .with(self.inventory.slots.get_key_space())
      .with(self.effects.get_key_space())
      .with(&self.attributes)
      .with(self.damage_types.get_key_space())
      .with(self.relations.factions.get_key_space())
      .with(self.facts.get_key_space())
      .with(self.events.get_key_space())
      .with(self.world_rules.get_key_space())
      .with(self.state_machines.get_key_space())
      .with(&*self.graph)
  }

  /// Returns read access to the inventories of `stores`, by the game's definitions.
  pub(crate) fn get_inventory<'a>(&'a self, stores: &'a InventoryStores) -> Inventory<'a> {
    Inventory {
      config: &self.inventory,
      items: &self.items,
      stores,
    }
  }

  /// Returns the change of the inventories of `stores` at `tick`, by the game's definitions.
  pub(crate) fn get_inventory_mut<'a>(&'a self, stores: &'a mut InventoryStores, tick: u64) -> InventoryMut<'a> {
    InventoryMut {
      config: &self.inventory,
      items: &self.items,
      stores,
      tick,
    }
  }

  /// Joins the values that `choices` give, by the game's definitions.
  ///
  /// # Errors
  ///
  /// Returns an error for what the definitions do not take.
  pub(crate) fn join_difficulties(
    &self,
    choices: &BTreeMap<String, DifficultyChoice>,
  ) -> Result<DifficultyValues, DifficultyError> {
    self.difficulties.join(choices, self.facts.get_definition_names())
  }

  /// Returns the rules and the state machines, which emit events and wait for them.
  pub fn get_logic(&self) -> LogicDefinitions<'_> {
    LogicDefinitions {
      rules: &self.world_rules,
      state_machines: &self.state_machines,
    }
  }

  /// Returns how blows move the bodies of creatures of `entity`; a man's for `None` and an entity without a shape.
  pub(crate) fn get_build(&self, entity: Option<&EntityName>) -> BodyBuild {
    entity.and_then(|entity| self.creature_shapes.find(entity)).map_or_else(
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
