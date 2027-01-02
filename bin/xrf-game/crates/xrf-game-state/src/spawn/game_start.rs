use std::sync::Arc;
use std::time::Instant;

use xrf_character::Characters;
use xrf_collections::BTreeMap;
use xrf_engine_target::XrayEngine;
use xrf_error::{XrfError, XrfResult};
use xrf_game_animation::AnimationConfig;
use xrf_game_config::{ConfigIssueLog, ConfigIssues, ConfigSource};
use xrf_game_facts::{FactDefinitions, FactValues, WorldFacts};
use xrf_game_graph::{GraphLevel, WorldGraph};
use xrf_game_inventory::{InventoryConfig, InventoryStores, SupplyList};
use xrf_game_objects::{ObjectId, ObjectRegistry, Placements};
use xrf_game_relations::FactionId;
use xrf_game_script::EventDefinitions;
use xrf_game_simulation::{SimulationCharacters, SimulationConfig, SimulationConfigParts, SmartSpawn};
use xrf_game_world::{Persistent, Store};

use crate::script::resolved_hooks::ResolvedHooks;
use crate::spawn::config::game_start_configs::GameStartConfigs;
use crate::spawn::faction_assignment::FactionAssignment;
use crate::spawn::game_custom_data::GameCustomData;
use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::game_placements::GamePlacements;
use crate::spawn::game_population::GamePopulation;
use crate::spawn::game_start_characters::GameStartCharacters;
use crate::spawn::game_start_parts::GameStartParts;
use crate::spawn::game_world_start::GameWorldStart;
use crate::spawn::level::level_contents::LevelContents;

/// Start of a new game, read from the tree's definitions and the run's configs while the level opens: what it was read
/// from, and the objects made of it.
pub struct GameStart {
  pub(crate) definitions: Arc<GameDefinitions>,
  pub(crate) configs: GameStartConfigs,
  pub(crate) hooks: ResolvedHooks,
  /// Specific characters and profiles, for creatures made in play and the communities of dead stalkers.
  pub(crate) characters: Arc<Characters>,
  /// Engine whose rules pick the characters.
  pub(crate) engine: XrayEngine,
  /// Gaits and death motions of the creatures that walk.
  pub(crate) animation: AnimationConfig,
  /// Graph of the world, shared with the level loader and the game's static data.
  pub graph: Arc<WorldGraph>,
  /// Level the game opens on.
  pub(crate) level: GraphLevel,
  /// Contents of that level.
  pub(crate) contents: LevelContents,
  pub objects: ObjectRegistry,
  pub(crate) player: ObjectId,
  /// Inventories, holding what creatures start with. Places stay empty until the owners come online.
  pub(crate) inventory_stores: InventoryStores,
  /// Faction of each person and squad the game starts with.
  pub(crate) factions: Store<FactionId, Persistent>,
  /// Values of the facts that do not start at their default.
  pub(crate) facts: WorldFacts,
  /// Custom data of every object, for rules that read it in play.
  pub(crate) custom_data: GameCustomData,
}

impl GameStart {
  /// Reads the start of a new game on the opened level from `parts`.
  ///
  /// The placed traders pick their characters and get their supplies, and then the start squads are created from the
  /// simulation configs, which nothing reads after the start. Config issues are logged.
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
          objects,
          player,
          level,
        },
      configs: source,
      definitions,
      characters,
      engine,
      seed,
      loadout,
      facts,
    } = parts;
    let facts: WorldFacts = Self::create_facts(&definitions.facts, &facts)?;
    let hooks: ResolvedHooks = Self::create_hooks(&definitions.events)?;
    let mut issues: ConfigIssues = ConfigIssues::default();
    let configs: GameStartConfigs = GameStartConfigs::read(
      source,
      definitions.entities.get_object_section(&objects, player),
      &mut issues,
    );

    configs.check_loot_counts(&definitions.loot_counts, &mut issues);
    definitions.creatures.log();
    definitions.entities.log();
    configs.log(&definitions.loot_counts);

    let characters: Arc<Characters> = Self::take_characters(characters, &mut issues);

    ConfigIssueLog {
      target: module_path!(),
      subject: "Config",
    }
    .log(&issues);
    ConfigIssueLog {
      target: module_path!(),
      subject: "World logic",
    }
    .warn(definitions.list_unknown_volumes(contents.values()).iter());

    let mut custom_data: GameCustomData = GameCustomData::of_placements(&placements, &definitions.entities, source);

    custom_data.enter_level(&level_placed.placements);

    let simulation: SimulationConfig = Self::read_simulation(source, &definitions, &graph, &placements);

    // Nothing reads the placements after the simulation configs, so they are dropped before the start squads are
    // created.
    drop(placements);

    let inventory: InventoryConfig = definitions.create_inventory_config();
    let mut population: GamePopulation<'_> = GamePopulation {
      definitions: &definitions,
      inventory: &inventory,
      graph: &graph,
      level: &level,
      characters: SimulationCharacters {
        characters: &characters,
        hooks: &hooks.characters,
        creature_types: &definitions.creatures.types,
        engine,
        seed,
      },
      objects,
      inventory_stores: InventoryStores::default(),
      custom_data,
    };
    let loadout: Option<Arc<SupplyList>> = population.find_player_loadout(player, loadout.as_ref())?;

    population.supply_placed(player, loadout.as_deref());
    population.create_squads(&simulation, FactValues::new(&definitions.facts, &facts), &contents);
    population.complete();

    let GamePopulation {
      objects,
      inventory_stores,
      custom_data,
      ..
    } = population;
    let factions: Store<FactionId, Persistent> = FactionAssignment {
      relations: &definitions.relations,
      entities: &definitions.entities,
      characters: &characters,
    }
    .assign_all(&objects, &placement_parts.characters);
    let animation: AnimationConfig = definitions
      .creatures
      .read_animation(source.get_system(), &definitions.entities);
    let contents: LevelContents = contents.remove(&level.id).unwrap_or_else(|| {
      log::warn!(
        "The contents of the level '{}' were not read, so it opens without them",
        level.name
      );

      LevelContents::default()
    });

    Ok(Self {
      definitions,
      configs,
      hooks,
      characters,
      engine,
      animation,
      graph: Arc::new(graph),
      level,
      contents,
      objects,
      player,
      inventory_stores,
      factions,
      facts,
      custom_data,
    })
  }

  /// Returns the characters that were `read`, adding the issues of that read to `issues`, and logs their number.
  fn take_characters(read: GameStartCharacters, issues: &mut ConfigIssues) -> Arc<Characters> {
    let GameStartCharacters {
      characters,
      issues: found,
      elapsed,
    } = read;

    issues.append(found);
    log::info!(
      "Characters: {} specific characters and {} profiles, read in {elapsed:.1?}",
      characters.get_characters().len(),
      characters.get_profiles().len()
    );

    Arc::new(characters)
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
  /// Returns an invalid error of a script module that the game cannot resolve.
  pub(crate) fn create_hooks(events: &EventDefinitions) -> XrfResult<ResolvedHooks> {
    ResolvedHooks::resolve(&[], events)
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
}
