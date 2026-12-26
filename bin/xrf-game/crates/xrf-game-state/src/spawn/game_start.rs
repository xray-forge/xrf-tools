use std::sync::Arc;
use std::time::Instant;

use xrf_character::Characters;
use xrf_engine_target::XrayEngine;
use xrf_error::XrfResult;
use xrf_game_alife::AlifeSettings;
use xrf_game_animation::{CreatureDeathMotions, CreatureGait, CreatureGaits};
use xrf_game_attributes::AttributeRegistry;
use xrf_game_ballistics::{BallisticsConfig, BlastConfigs};
use xrf_game_behaviour::{MonsterAttackConfigs, PerceptionConfigs, StaggerConfigs};
use xrf_game_collision::CreatureShapes;
use xrf_game_config::{ConfigFile, ConfigIssueLog, ConfigIssues, ConfigSource};
use xrf_game_death::{BodyReleaseConfig, DeathLootConfig};
use xrf_game_effects::EffectDefinitions;
use xrf_game_graph::{GameGraph, GamePatrols};
use xrf_game_health::HealthConfigs;
use xrf_game_inventory::{InventoryConfig, InventoryMut, InventoryStores, ItemDefinitions};
use xrf_game_navigation::LocomotionConfig;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_simulation::{SimulationCharacters, SimulationConfig, SimulationStart, SimulationStartReport, SmartSpawn};
use xrf_game_sound::MaterialSoundsConfig;
use xrf_game_weapons::WeaponDefinitions;

use crate::script::resolved_hooks::ResolvedHooks;
use crate::script::script_module::ScriptModule;
use crate::spawn::config::game_alife_config::GameAlifeConfig;
use crate::spawn::config::game_player_config::GamePlayerConfig;
use crate::spawn::config::game_start_configs::GameStartConfigs;
use crate::spawn::game_custom_data::GameCustomData;
use crate::spawn::game_ladders::GameLadders;
use crate::spawn::game_spawn::GameSpawn;
use crate::spawn::game_spawn_start::GameSpawnStart;
use crate::spawn::game_start_characters::GameStartCharacters;
use crate::spawn::game_start_parts::GameStartParts;
use crate::spawn::game_supplies::GameSupplies;
use crate::time::game_clock::GameClock;

/// New game start read from the tree spawn and the run's configs while the level opens: spawn objects and the player,
/// the game graph and patrols, A-Life's settings, resolved hooks, start graph level, every level's ladders, and player,
/// sound, bullet, creature, attribute and effect configs.
pub struct GameStart {
  pub objects: ObjectRegistry,
  pub(crate) player: ObjectId,
  /// The spawn's game graph, shared with the level loader and the game's static data.
  pub graph: Arc<GameGraph>,
  /// The spawn's patrol paths by name.
  pub(crate) patrols: GamePatrols,
  /// A-Life's settings from `[alife]`.
  pub(crate) alife: AlifeSettings,
  /// Day clock from `[alife]`.
  pub(crate) clock: GameClock,
  pub(crate) hooks: ResolvedHooks,
  /// The level the actor stands on, which the game starts on.
  pub(crate) level: String,
  pub(crate) graph_level: Option<u8>,
  /// Every level's ladders, shared with the levels the game moves to.
  pub ladders: Arc<GameLadders>,
  pub(crate) player_config: GamePlayerConfig,
  /// Collide sound volumes from `[sound]`.
  pub(crate) material_sounds: MaterialSoundsConfig,
  /// What bullets fly by, from `[bullet_manager]`.
  pub(crate) ballistics: BallisticsConfig,
  /// How each exploding section blasts.
  pub(crate) blasts: BlastConfigs,
  /// How each monster section strikes and leaps.
  pub(crate) monster_attacks: MonsterAttackConfigs,
  pub(crate) staggers: StaggerConfigs,
  /// What every creature section gives its hits.
  pub(crate) health: HealthConfigs,
  /// What each creature section remembers and hears.
  pub(crate) perception: PerceptionConfigs,
  /// The form each creature section stands in for the player to collide with.
  pub(crate) creature_shapes: CreatureShapes,
  /// The attributes creatures have.
  pub(crate) attributes: AttributeRegistry,
  /// Every effect the tree defines.
  pub(crate) effects: EffectDefinitions,
  /// Creatures' speeds and turning rates by section.
  pub(crate) locomotion: LocomotionConfig,
  /// The speeds each walking creature section's cycles are chosen by, from `locomotion`.
  pub(crate) gaits: CreatureGaits,
  /// The death motions each walking creature section draws from.
  pub(crate) death_motions: CreatureDeathMotions,
  /// How owners carry, from `[inventory]`.
  pub(crate) inventory: InventoryConfig,
  /// Every item section as the inventory reads it.
  pub(crate) items: Arc<ItemDefinitions>,
  /// How each firearm fires.
  pub(crate) weapons: Arc<WeaponDefinitions>,
  /// Every owner's inventory, empty of places until owners come online, with the supplies stalkers and traders are
  /// made with.
  pub(crate) inventory_stores: InventoryStores,
  /// Death loot's rules from `managers\drop_manager.ltx`.
  pub(crate) death_loot: DeathLootConfig,
  /// Body release's rules from `managers\release_body_manager.ltx`.
  pub(crate) body_release: BodyReleaseConfig,
  /// Every object's custom data, for rules reading it after the start.
  pub(crate) custom_data: GameCustomData,
  /// Every specific character and profile, for creatures made in play and dead stalkers' communities.
  pub(crate) characters: Arc<Characters>,
  /// The engine whose rules characters are picked by.
  pub(crate) engine: XrayEngine,
}

impl GameStart {
  /// Reads what a new game starts with besides player movement from `parts`: spawn objects and the player, the spawn's
  /// graph and patrols, simulation start squads from the simulation configs, which no step reads after the start, and
  /// A-Life's settings from `[alife]`. The game starts on the actor's level.
  ///
  /// # Errors
  ///
  /// Returns an error when the hooks do not resolve.
  pub fn read(parts: GameStartParts<'_>) -> XrfResult<Self> {
    let GameStartParts {
      spawn: GameSpawnStart {
        spawn,
        mut objects,
        player,
        level,
        ..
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
    } = parts;
    let level_name: &str = &level.name;
    let graph_level: Option<u8> = Some(level.id);
    let mut issues: ConfigIssues = ConfigIssues::default();
    let GameAlifeConfig { settings, clock } = GameAlifeConfig::read(configs, &mut issues);
    let player_config: GamePlayerConfig = GamePlayerConfig::read(configs, &mut issues);
    let material_sounds: MaterialSoundsConfig = GameStartConfigs::read_material_sounds(configs, &mut issues);
    let ballistics: BallisticsConfig = GameStartConfigs::read_ballistics(configs, &mut issues);
    let blasts: BlastConfigs = BlastConfigs::read(configs.get_system());
    let monster_attacks: MonsterAttackConfigs = MonsterAttackConfigs::read(configs.get_system());
    let staggers: StaggerConfigs = StaggerConfigs::read(configs.get_system());
    let health: HealthConfigs = HealthConfigs::new(
      Arc::clone(&definitions.creatures),
      GameStartConfigs::read_ranks(configs, &mut issues),
      Arc::clone(&definitions.armors),
    );
    let perception: PerceptionConfigs = PerceptionConfigs::read(configs.get_system());
    let creature_shapes: CreatureShapes = CreatureShapes::read(configs.get_system());
    let attributes: AttributeRegistry = AttributeRegistry::default();
    let effects: EffectDefinitions = definitions.effects.clone();
    let locomotion: LocomotionConfig = LocomotionConfig::read(configs.get_system(), &mut issues);
    let inventory: InventoryConfig = InventoryConfig::read(configs.get_system(), &mut issues);
    let items: Arc<ItemDefinitions> = Arc::clone(&definitions.items);
    let mut inventory_stores: InventoryStores = InventoryStores::default();
    let death_loot: DeathLootConfig = GameStartConfigs::read_death_loot(configs, &mut issues);
    let body_release: BodyReleaseConfig = GameStartConfigs::read_body_release(configs, &mut issues);

    if let Some(issue) = items.check_sections(configs.get_system()) {
      log::warn!("Items: {issue}");
    }

    if let Some(issue) = definitions.check_creature_sections(configs.get_system()) {
      log::warn!("Creatures: {issue}");
    }

    log::info!("Health: {} creature sections", definitions.creatures.len());
    log::info!("Locomotion: {} creature sections walk", locomotion.len());
    log::info!(
      "Death loot: {} items kept, {} sections of drops or multipliers, counts for {} difficulties",
      death_loot.count_kept(),
      death_loot.count_sections(),
      death_loot.count_difficulties()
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

    let ladders: Arc<GameLadders> = Arc::new(GameLadders::of_spawn(&spawn.placed));
    let mut custom_data: GameCustomData = GameCustomData::of_spawn(&spawn.placed, configs);
    let simulation: SimulationConfig = Self::read_simulation(configs, &spawn);
    let GameSpawn {
      placed, graph, patrols, ..
    } = spawn;

    // Nothing reads the spawn's placed objects past the simulation read, so they go before the start squads are made.
    drop(placed);

    let graph: Arc<GameGraph> = Arc::new(graph);
    let hooks: ResolvedHooks = Self::create_hooks()?;
    let picker: SimulationCharacters<'_> = SimulationCharacters {
      characters: &characters,
      hooks: &hooks.characters,
      engine,
      seed,
    };
    let mut supplies: GameSupplies<'_> = GameSupplies {
      characters: &characters,
      custom_data: &mut custom_data,
      graph: &graph,
      seed,
    };
    let picked: Instant = Instant::now();
    // The spawn's traders are registered before the start squads are made, each picking as it is and then supplied, as
    // `CALifeSimulatorBase::create` calls `spawn_supplies` on each spawn object.
    let spawn_issues: Vec<String> = picker.pick_all(&mut objects);
    let (spawn_made, spawn_supply_issues): (usize, Vec<String>) = supplies.give(
      &mut objects,
      InventoryMut {
        config: &inventory,
        items: &items,
        stores: &mut inventory_stores,
        tick: 0,
      },
      player,
    );

    log::info!(
      "The spawn's {} traders picked their specific characters and were made with {spawn_made} items, {} issues, in \
       {:.1?}",
      objects.get_traders().len(),
      spawn_issues.len() + spawn_supply_issues.len(),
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
    .warn(spawn_supply_issues.iter());

    let created: Instant = Instant::now();
    let mut start_made: usize = 0;
    // Each start member is supplied as it is created, so its items take the ids after it, as `create_npc`'s do.
    let report: SimulationStartReport = SimulationStart {
      config: &simulation,
      graph: &graph,
      patrols: &patrols,
      functions: &hooks.functions,
      characters: &picker,
      seed,
    }
    .create(&mut objects, &mut |objects: &mut ObjectRegistry, member: ObjectId| {
      let (made, issues): (usize, Vec<String>) = supplies.give_one(
        objects,
        InventoryMut {
          config: &inventory,
          items: &items,
          stores: &mut inventory_stores,
          tick: 0,
        },
        member,
      );

      start_made += made;
      issues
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

    let gaits: CreatureGaits = Self::read_gaits(&locomotion);
    let death_motions: CreatureDeathMotions = Self::read_death_motions(configs.get_system(), &locomotion);

    Ok(Self {
      objects,
      player,
      graph,
      patrols,
      alife: settings,
      clock,
      hooks,
      level: level.name,
      graph_level,
      ladders,
      player_config,
      material_sounds,
      ballistics,
      blasts,
      monster_attacks,
      staggers,
      health,
      perception,
      creature_shapes,
      attributes,
      effects,
      locomotion,
      gaits,
      death_motions,
      inventory,
      items,
      weapons: Arc::clone(&definitions.weapons),
      inventory_stores,
      death_loot,
      body_release,
      custom_data,
      characters,
      engine,
    })
  }

  /// Resolves every hook the game calls from the scripts loaded, each system's default where no script replaces it.
  /// No script runtime loads scripts yet, so every hook holds its default.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a script function no hook of its shape takes.
  pub(crate) fn create_hooks() -> XrfResult<ResolvedHooks> {
    ResolvedHooks::resolve(&ScriptModule::default())
  }

  /// Reads the simulation configs from `configs` for `spawn`'s levels and smart terrains, logging what they hold and
  /// their issues.
  fn read_simulation(configs: &dyn ConfigSource, spawn: &GameSpawn) -> SimulationConfig {
    let started: Instant = Instant::now();
    let levels: Vec<String> = spawn
      .graph
      .get_levels()
      .iter()
      .map(|level| level.name.clone())
      .collect();
    let simulation: SimulationConfig = SimulationConfig::read(configs, &levels, &SmartSpawn::of_spawn(&spawn.placed));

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

    simulation
  }

  /// Returns the gait of every creature section `locomotion` walks: its walking and running speeds.
  fn read_gaits(locomotion: &LocomotionConfig) -> CreatureGaits {
    CreatureGaits::new(
      locomotion
        .iter()
        .map(|(section, settings)| {
          (
            String::from(section),
            CreatureGait {
              walk_speed: settings.max_walk_speed,
              run_speed: settings.max_run_speed,
            },
          )
        })
        .collect(),
    )
  }

  /// Returns the death motions each creature section `locomotion` walks names, from its `random_death_animations`.
  fn read_death_motions(system: &ConfigFile, locomotion: &LocomotionConfig) -> CreatureDeathMotions {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let death_motions: CreatureDeathMotions = CreatureDeathMotions::new(
      locomotion
        .iter()
        .filter_map(|(section, _)| {
          let motions: Vec<Arc<str>> = system
            .read_section(section, &mut issues)?
            .read_names(CreatureDeathMotions::RANDOM_KEY)
            .into_iter()
            .map(Arc::from)
            .collect();

          (!motions.is_empty()).then(|| (String::from(section), motions))
        })
        .collect(),
    );

    log::info!(
      "{} of {} walking creature sections name death motions",
      death_motions.len(),
      locomotion.len()
    );

    death_motions
  }
}
