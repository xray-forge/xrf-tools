use std::sync::Arc;
use std::time::Instant;

use xrf_character::Characters;
use xrf_collections::BTreeMap;
use xrf_engine_target::XrayEngine;
use xrf_error::{XrfError, XrfResult};
use xrf_game_alife::AlifeSettings;
use xrf_game_animation::{CreatureDeathMotions, CreatureGait, CreatureGaits, CreatureKind};
use xrf_game_attributes::AttributeRegistry;
use xrf_game_ballistics::{BallisticsConfig, ExplosionDefinitions, ProjectileDefinitions};
use xrf_game_config::{ConfigFile, ConfigIssueLog, ConfigIssues, ConfigSource};
use xrf_game_contract::BodyZones;
use xrf_game_death::{BodyReleaseConfig, DeathLootConfig, LootCountsDefinitions};
use xrf_game_effects::EffectDefinitions;
use xrf_game_facts::{FactDefinitions, FactValues, WorldFacts};
use xrf_game_graph::{GamePatrols, LevelId, WorldGraph};
use xrf_game_health::HealthConfigs;
use xrf_game_inventory::{Inventory, InventoryConfig, InventoryMut, InventoryStores, ItemDefinitions, SupplyList};
use xrf_game_navigation::LocomotionSettings;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry, Placements};
use xrf_game_relations::{FactionId, RelationDefinitions};
use xrf_game_script::{EventDefinitions, RuleDefinitions, ScriptModule, StateMachineDefinitions};
use xrf_game_simulation::{
  SimulationCharacters, SimulationConfig, SimulationConfigParts, SimulationStart, SimulationStartReport, SmartSpawn,
};
use xrf_game_sound::MaterialSoundsConfig;
use xrf_game_volumes::LevelVolume;
use xrf_game_weapons::WeaponDefinitions;
use xrf_game_world::{Persistent, Store};

use crate::damage::damage_type_definitions::DamageTypeDefinitions;
use crate::difficulty::difficulty_definitions::DifficultyDefinitions;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::spawn::config::game_alife_config::GameAlifeConfig;
use crate::spawn::config::game_player_config::GamePlayerConfig;
use crate::spawn::config::game_start_configs::GameStartConfigs;
use crate::spawn::entity::game_entities::GameEntities;
use crate::spawn::faction_assignment::FactionAssignment;
use crate::spawn::game_creatures::GameCreatures;
use crate::spawn::game_custom_data::GameCustomData;
use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::game_placements::GamePlacements;
use crate::spawn::game_start_characters::GameStartCharacters;
use crate::spawn::game_start_parts::GameStartParts;
use crate::spawn::game_supplies::GameSupplies;
use crate::spawn::game_supplies_report::GameSuppliesReport;
use crate::spawn::game_world_start::GameWorldStart;
use crate::spawn::level::level_contents::LevelContents;
use crate::spawn::placement::placement_lights::PlacementLights;
use crate::time::game_clock::GameClock;

/// Start of a new game, read from the tree spawn and the run's configs while the level opens.
pub struct GameStart {
  pub objects: ObjectRegistry,
  pub(crate) player: ObjectId,
  /// Graph of the world, shared with the level loader and the game's static data.
  pub graph: Arc<WorldGraph>,
  /// Contents of the level.
  pub(crate) contents: LevelContents,
  /// Lights that the objects of the whole world give.
  pub(crate) lights: Arc<PlacementLights>,
  /// A-Life settings from `[alife]`.
  pub(crate) alife: AlifeSettings,
  /// Day clock from `[alife]`.
  pub(crate) clock: GameClock,
  pub(crate) hooks: ResolvedHooks,
  /// Level the game opens on.
  pub(crate) level: String,
  pub(crate) graph_level: Option<LevelId>,
  /// Volumes of the level, such as quest zones.
  pub volumes: Vec<LevelVolume>,
  pub(crate) player_config: GamePlayerConfig,
  /// Values of the facts that do not start at their default.
  pub(crate) world_facts: WorldFacts,
  /// Collide sound volumes from `[sound]`.
  pub(crate) material_sounds: MaterialSoundsConfig,
  /// Bullet settings from `[bullet_manager]`.
  pub(crate) ballistics: BallisticsConfig,
  /// Explosion of each entity that has one.
  pub(crate) explosions: Arc<ExplosionDefinitions>,
  /// Flight of each entity that can be thrown or launched.
  pub(crate) projectiles: Arc<ProjectileDefinitions>,
  /// Creatures the tree defines.
  pub(crate) creatures: GameCreatures,
  /// Entities by name.
  pub(crate) entities: Arc<GameEntities>,
  /// Hit settings of every creature, by entity.
  pub(crate) health: HealthConfigs,
  /// Attributes creatures have.
  pub(crate) attributes: AttributeRegistry,
  /// Effects the tree defines.
  pub(crate) effects: EffectDefinitions,
  /// Facts the tree defines.
  pub(crate) facts: Arc<FactDefinitions>,
  /// Events that rules and state machines wait for: the game's own and those the tree declares.
  pub(crate) events: Arc<EventDefinitions>,
  /// Rules of the world's logic that the tree defines.
  pub(crate) world_rules: Arc<RuleDefinitions>,
  /// State machines of the world's logic that the tree defines.
  pub(crate) state_machines: Arc<StateMachineDefinitions>,
  /// Walking and running speeds of each walking creature, by entity, by which its motions are chosen.
  pub(crate) gaits: CreatureGaits,
  /// Death motions of each walking creature, by entity.
  pub(crate) death_motions: CreatureDeathMotions,
  /// Carrying rules from `[inventory]`.
  pub(crate) inventory: InventoryConfig,
  /// Item definitions by entity.
  pub(crate) items: Arc<ItemDefinitions>,
  /// Weapon definitions by entity.
  pub(crate) weapons: Arc<WeaponDefinitions>,
  /// Inventories, holding what creatures start with. Places stay empty until the owners come online.
  pub(crate) inventory_stores: InventoryStores,
  /// Death loot rules from `managers\drop_manager.ltx`.
  pub(crate) death_loot: DeathLootConfig,
  /// Counts of what the dead drop.
  pub(crate) loot_counts: Arc<LootCountsDefinitions>,
  /// Zones of a body that the tree defines.
  pub(crate) body_zones: Arc<BodyZones>,
  /// Damage types that the tree defines.
  pub(crate) damage_types: Arc<DamageTypeDefinitions>,
  /// Relations that the tree defines.
  pub(crate) relations: Arc<RelationDefinitions>,
  /// Faction of each person and squad the game starts with.
  pub(crate) factions: Store<FactionId, Persistent>,
  /// Difficulties that the tree defines.
  pub(crate) difficulties: Arc<DifficultyDefinitions>,
  /// Body release rules from `managers\release_body_manager.ltx`.
  pub(crate) body_release: BodyReleaseConfig,
  /// Custom data of every object, for rules that read it in play.
  pub(crate) custom_data: GameCustomData,
  /// Specific characters and profiles, for creatures made in play and the communities of dead stalkers.
  pub(crate) characters: Arc<Characters>,
  /// Engine whose rules pick the characters.
  pub(crate) engine: XrayEngine,
}

impl GameStart {
  /// Reads the start of a new game on the opened level from `parts`.
  ///
  /// Traders pick their characters and get their supplies, and the start squads are created from the simulation
  /// configs, which nothing reads after the start. Config issues are logged.
  ///
  /// # Errors
  ///
  /// Returns an error when the hooks do not resolve, the player cannot have the loadout chosen for it, or a fact does
  /// not take its first value.
  pub fn read(parts: GameStartParts<'_>) -> XrfResult<Self> {
    let GameStartParts {
      world:
        GameWorldStart {
          graph,
          mut contents,
          placed:
            GamePlacements {
              placements,
              parts: placement_parts,
              ..
            },
          level_placed,
          mut objects,
          player,
          level,
        },
      configs,
      definitions,
      characters:
        GameStartCharacters {
          characters,
          issues: character_issues,
          elapsed: characters_read,
        },
      engine,
      seed,
      loadout,
      facts,
    } = parts;
    let level_name: &str = &level.name;
    let graph_level: Option<LevelId> = Some(level.id);
    let mut issues: ConfigIssues = ConfigIssues::default();
    let GameAlifeConfig { settings, clock } = GameAlifeConfig::read(configs, &mut issues);
    let actor: &str = definitions.entities.get_object_section(&objects, player);
    let player_config: GamePlayerConfig = GamePlayerConfig::read(configs, actor, &mut issues);
    let world_facts: WorldFacts = Self::create_facts(&definitions.facts, &facts)?;
    let material_sounds: MaterialSoundsConfig = GameStartConfigs::read_material_sounds(configs, &mut issues);
    let ballistics: BallisticsConfig = GameStartConfigs::read_ballistics(configs, &mut issues);
    let attributes: AttributeRegistry = definitions.attributes.clone();
    let health: HealthConfigs = definitions.create_health_configs(GameStartConfigs::read_ranks(configs, &mut issues));
    let effects: EffectDefinitions = definitions.effects.clone();
    let creatures: GameCreatures = definitions.creatures.clone();
    let inventory: InventoryConfig = definitions.create_inventory_config();
    let items: Arc<ItemDefinitions> = Arc::clone(&definitions.items);
    let mut inventory_stores: InventoryStores = InventoryStores::default();
    let death_loot: DeathLootConfig = GameStartConfigs::read_death_loot(configs, &mut issues);

    if death_loot.count_sections() > 0 && !definitions.loot_counts.has_default() {
      issues.push_file(
        DeathLootConfig::FILE,
        "names drops, but nothing declares [loot_counts.default], so the dead drop only what another table counts",
      );
    }

    let body_release: BodyReleaseConfig = GameStartConfigs::read_body_release(configs, &mut issues);

    definitions.creatures.log();
    definitions.entities.log();
    log::info!(
      "Death loot: {} items kept, {} sections of drops or multipliers, {} tables of counts",
      death_loot.count_kept(),
      death_loot.count_sections(),
      definitions.loot_counts.count()
    );
    log::info!(
      "Body release: past {} corpses, those lain {:?} beyond {} m of the player go",
      body_release.max_bodies,
      body_release.idle_after_death,
      body_release.min_distance
    );
    let characters: Arc<Characters> = Arc::new(characters);

    issues.append(character_issues);

    log::info!(
      "Characters: {} specific characters and {} profiles, read in {characters_read:.1?}",
      characters.get_characters().len(),
      characters.get_profiles().len()
    );
    ConfigIssueLog {
      target: module_path!(),
      subject: "Config",
    }
    .log(&issues);

    log::info!(
      "A-Life switches objects online within {} m and offline beyond {} m, every {:?}; the day starts at {:.0} s \
       past midnight, {} game seconds a second",
      settings.get_online_distance(),
      settings.get_offline_distance(),
      settings.get_update_interval(),
      clock.start_time,
      clock.factor
    );

    ConfigIssueLog {
      target: module_path!(),
      subject: "World logic",
    }
    .warn(definitions.list_unknown_volumes(contents.values()).iter());

    let mut custom_data: GameCustomData = GameCustomData::of_placements(&placements, &definitions.entities, configs);

    custom_data.enter_level(&level_placed.placements);

    let simulation: SimulationConfig = Self::read_simulation(configs, definitions, &graph, &placements);

    // Nothing reads the placements after the simulation configs, so they are dropped before the start squads are
    // created.
    drop(placements);

    let graph: Arc<WorldGraph> = Arc::new(graph);
    let hooks: ResolvedHooks = Self::create_hooks()?;
    let picker: SimulationCharacters<'_> = SimulationCharacters {
      characters: &characters,
      hooks: &hooks.characters,
      creature_types: &creatures.types,
      engine,
      seed,
    };
    let player_loadout: Option<Arc<SupplyList>> = match &loadout {
      Some(choice) => Some(
        Inventory {
          config: &inventory,
          items: &items,
          stores: &inventory_stores,
        }
        .check_loadout(&objects, player, choice)
        .map_err(|error| XrfError::invalid(format!("the player cannot start with the {choice}: {error}")))?,
      ),
      None => inventory.loadouts.find(&objects, player),
    };
    let mut supplies: GameSupplies<'_> = GameSupplies {
      characters: &characters,
      custom_data: &mut custom_data,
      graph: &graph,
      seed,
    };
    let picked: Instant = Instant::now();
    // The placed traders come before the start squads, each picking a character and then supplied, as
    // `CALifeSimulatorBase::create` calls `spawn_supplies` on each spawn object.
    let spawn_issues: Vec<String> = picker.pick_all(&mut objects);
    let supplied: GameSuppliesReport = supplies.give(
      &mut objects,
      InventoryMut {
        config: &inventory,
        items: &items,
        stores: &mut inventory_stores,
        tick: 0,
      },
      player,
      player_loadout.as_deref(),
    );

    log::info!(
      "The {} placed traders picked their specific characters and were made with {} items, {} issues, in {:.1?}",
      objects.get_traders().len(),
      supplied.made,
      spawn_issues.len() + supplied.issues.len(),
      picked.elapsed()
    );
    ConfigIssueLog {
      target: module_path!(),
      subject: "Characters",
    }
    .warn(spawn_issues.iter());
    ConfigIssueLog {
      target: module_path!(),
      subject: "Supplies",
    }
    .warn(supplied.issues.iter());

    let created: Instant = Instant::now();
    let mut start_made: usize = 0;
    let patrols: BTreeMap<LevelId, Arc<GamePatrols>> = contents
      .iter()
      .map(|(level, contents)| (*level, Arc::clone(&contents.patrols)))
      .collect();
    // Each member is supplied as it is created, so its items take the ids after it, as in `create_npc`.
    let report: SimulationStartReport = SimulationStart {
      config: &simulation,
      graph: &graph,
      patrols: &patrols,
      facts: FactValues::new(&definitions.facts, &world_facts),
      characters: &picker,
      smart_terrains: definitions.entities.get_smart_terrains(),
      seed,
    }
    .create(&mut objects, &mut |objects: &mut ObjectRegistry, member: ObjectId| {
      let supplied: GameSuppliesReport = supplies.give_one(
        objects,
        &mut InventoryMut {
          config: &inventory,
          items: &items,
          stores: &mut inventory_stores,
          tick: 0,
        },
        member,
      );

      start_made += supplied.made;
      supplied.list_issues()
    });
    let on_level: usize = graph_level.map_or(0, |level| {
      objects
        .get_groups()
        .iter()
        .filter(|(id, _)| objects.get_level(*id) == Some(level))
        .count()
    });

    log::info!(
      "New game starts {} squads of {} members made with {start_made} items, {on_level} squads on '{level_name}', {} \
       issues, in {:.1?}",
      report.squads,
      report.members,
      report.issues.len(),
      created.elapsed()
    );
    ConfigIssueLog {
      target: module_path!(),
      subject: "Start",
    }
    .warn(report.issues.iter());

    let created: Vec<ObjectId> = objects.get_records().iter().map(|(id, _)| id).collect();

    definitions.entities.fill_made(&mut objects, &created);

    let named: usize = custom_data.give_story_ids(&mut objects, &created);

    log::info!("The entities give {named} of the new game's objects their story ids, beside those placed with one");

    let factions: Store<FactionId, Persistent> = FactionAssignment {
      relations: &definitions.relations,
      entities: &definitions.entities,
      characters: &characters,
    }
    .assign_all(&objects, &placement_parts.characters);
    let gaits: CreatureGaits = Self::read_gaits(&creatures);
    let death_motions: CreatureDeathMotions =
      Self::read_death_motions(configs.get_system(), &definitions.entities, &creatures.locomotions);

    let contents: LevelContents = contents.remove(&level.id).unwrap_or_default();
    let volumes: Vec<LevelVolume> = definitions.create_volumes(&level.name, &contents);

    Ok(Self {
      objects,
      player,
      graph,
      contents,
      lights: Arc::new(definitions.placements.create_lights()),
      alife: settings,
      clock,
      hooks,
      level: level.name,
      graph_level,
      volumes,
      player_config,
      world_facts,
      material_sounds,
      ballistics,
      explosions: Arc::clone(&definitions.explosions),
      projectiles: Arc::clone(&definitions.projectiles),
      creatures,
      entities: Arc::clone(&definitions.entities),
      health,
      attributes,
      effects,
      facts: Arc::clone(&definitions.facts),
      events: Arc::clone(&definitions.events),
      world_rules: Arc::clone(&definitions.rules),
      state_machines: Arc::clone(&definitions.state_machines),
      gaits,
      death_motions,
      inventory,
      items,
      weapons: Arc::clone(&definitions.weapons),
      inventory_stores,
      death_loot,
      loot_counts: Arc::clone(&definitions.loot_counts),
      body_zones: Arc::clone(&definitions.body_zones),
      damage_types: Arc::clone(&definitions.damage_types),
      relations: Arc::clone(&definitions.relations),
      factions,
      difficulties: Arc::clone(&definitions.difficulties),
      body_release,
      custom_data,
      characters,
      engine,
    })
  }

  /// Creates the facts of a new game, with the values `facts` gives by name. None counts as changed, as the world
  /// starts so.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a fact that no definition declares, or that does not take its value.
  fn create_facts(definitions: &FactDefinitions, facts: &BTreeMap<String, String>) -> XrfResult<WorldFacts> {
    let mut world: WorldFacts = WorldFacts::default();

    for (fact, value) in facts {
      world
        .set(definitions, fact, Some(value))
        .map_err(|error| XrfError::invalid(format!("the game cannot start: {error}")))?;
    }

    world.take_changed();

    Ok(world)
  }

  /// Resolves every hook the game calls. No script runtime loads scripts yet, so every hook is its system's default.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a script function that fits no hook.
  pub(crate) fn create_hooks() -> XrfResult<ResolvedHooks> {
    ResolvedHooks::resolve(&ScriptModule::default())
  }

  /// Reads the simulation configs for the levels and smart terrains of `placements`, with conditions over the facts of
  /// `definitions`, logging their counts and issues.
  fn read_simulation(
    configs: &dyn ConfigSource,
    definitions: &GameDefinitions,
    graph: &WorldGraph,
    placements: &Placements,
  ) -> SimulationConfig {
    let started: Instant = Instant::now();
    let levels: Vec<String> = graph.get_levels().iter().map(|level| level.name.clone()).collect();
    let simulation: SimulationConfig = SimulationConfig::read(SimulationConfigParts {
      configs,
      facts: &definitions.facts,
      levels: &levels,
      smarts: &SmartSpawn::of_placements(placements, definitions.entities.get_smart_terrains()),
    });

    log::info!(
      "Simulation: {} smart terrains, {} squad sections, {} start squads, {} behaviours, {} props, {} issues, read in \
       {:.1?}",
      simulation.get_smarts().len(),
      simulation.get_squads().len(),
      simulation.get_start().len(),
      simulation.count_behaviours(),
      simulation.count_props(),
      simulation.get_issues().len(),
      started.elapsed()
    );

    ConfigIssueLog {
      target: module_path!(),
      subject: "Simulation",
    }
    .warn(simulation.get_issues().iter());
    ConfigIssueLog {
      target: module_path!(),
      subject: "Squads",
    }
    .warn(definitions.list_idle_squads(simulation.get_squads()).iter());

    simulation
  }

  /// Returns the body kind and speeds of every walking entity of `creatures` whose type has motions.
  fn read_gaits(creatures: &GameCreatures) -> CreatureGaits {
    CreatureGaits::new(
      creatures
        .locomotions
        .iter()
        .filter_map(|(entity, settings)| {
          Some((
            entity.clone(),
            CreatureGait {
              kind: CreatureKind::of_type(creatures.types.get(entity)?)?,
              walk_speed: settings.max_walk_speed,
              run_speed: settings.max_run_speed,
            },
          ))
        })
        .collect(),
    )
  }

  /// Returns the death motions of each of `entities` in `locomotion`, from the `random_death_animations` of its
  /// config section.
  fn read_death_motions(
    system: &ConfigFile,
    entities: &GameEntities,
    locomotion: &BTreeMap<EntityName, LocomotionSettings>,
  ) -> CreatureDeathMotions {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let death_motions: CreatureDeathMotions = CreatureDeathMotions::new(
      locomotion
        .keys()
        .filter_map(|entity| {
          let motions: Vec<Arc<str>> = system
            .read_section(entities.get_section(entity), &mut issues)?
            .read_names(CreatureDeathMotions::RANDOM_KEY)
            .into_iter()
            .map(Arc::from)
            .collect();

          (!motions.is_empty()).then(|| (entity.clone(), motions))
        })
        .collect(),
    );

    log::info!(
      "{} of {} walking creatures name death motions",
      death_motions.len(),
      locomotion.len()
    );

    death_motions
  }
}
