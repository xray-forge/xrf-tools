use std::fmt::Display;
use std::sync::Arc;
use std::time::Instant;

use rayon::ThreadPool;
use xrf_character::Characters;
use xrf_error::{XrfError, XrfResult};
use xrf_game_alife::{Alife, AlifeData, AlifeHooks};
use xrf_game_animation::{CreatureDeathMotions, CreatureGait, CreatureGaits, CreatureMotions};
use xrf_game_ballistics::{Ballistics, BallisticsConfig, BulletMaterials};
use xrf_game_body::{CreatureBodies, HitBoxCache};
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigSource};
use xrf_game_health::{Health, HealthConfigs, HealthHooks};
use xrf_game_hooks::HookRegistry;
use xrf_game_inventory::{Inventory, InventoryConfig, ItemConfigs};
use xrf_game_loop::LoopSession;
use xrf_game_movement::{CollisionMaterials, FlyMode, Movement, MovementHooks, MovementLadder, MovementModes};
use xrf_game_navigation::{FormationSlots, Locomotion, LocomotionConfig, Navigation, NavigationGrid, PatrolRoutes};
use xrf_game_objects::ObjectRegistry;
use xrf_game_simulation::{
  CharacterHooks, SimulationCharacters, SimulationConfig, SimulationStart, SimulationStartReport, SmartSpawn,
};
use xrf_game_sound::{MaterialSoundTable, MaterialSounds, MaterialSoundsConfig, SoundHooks};
use xrf_game_vitals::Stamina;
use xrf_game_weapons::{WeaponConfigs, WeaponHooks, Weapons};
use xrf_game_world::{GameWorld, RandomStreams};
use xrf_gamemtl::GameMtlFile;
use xrf_level_source::{LevelEnvironment, LevelRenderSource};
use xrf_physics::PhysicsWorld;
use xrf_world::WorldLevelSource;

use crate::hit::game_skeleton_source::GameSkeletonSource;
use crate::host::game_alife_config::GameAlifeConfig;
use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::host::game_player_config::GamePlayerConfig;
use crate::hud::game_crosshair_config::GameCrosshairConfig;
use crate::input::game_controls::GameControls;
use crate::level::game_level::GameLevel;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::record::game_recorder::GameRecorder;
use crate::record::game_recording_header::GameRecordingHeader;
use crate::record::game_replay::GameReplay;
use crate::session::game_ladders::GameLadders;
use crate::session::game_level_loader::GameLevelLoader;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::game_spawn::GameSpawn;
use crate::session::game_spawn_start::GameSpawnStart;
use crate::session::game_start::GameStart;
use crate::session::game_supplies::GameSupplies;
use crate::session::game_weapon_configs::GameWeaponConfigs;
use crate::sound::game_sound_cues::GameSoundCues;
use crate::state::game_level_state::GameLevelState;
use crate::state::game_pause_reason::GamePauseReason;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;
use crate::time::game_time::GameTime;
use crate::view::camera_effects::game_camera_effects_config::GameCameraEffectsConfig;
use crate::visual::game_creature_visuals::GameCreatureVisuals;
use crate::visual::game_idle_poses::GameIdlePoses;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_object_visuals::GameObjectVisuals;
use crate::visual::game_player_hud::GamePlayerHud;
use crate::visual::spawn_id_index::SpawnIdIndex;

/// Everything a load opens before the loop steps, with the run's host (tree, configs, materials, audio server): the
/// world level source and the game state. It knows nothing of the window, render thread or loop.
pub struct GameSession {
  pub host: Arc<GameHost>,
  /// Level source for the world.
  pub source: Arc<dyn WorldLevelSource>,
  /// Level environment for weather presentation; `None` when it does not read.
  pub environment: Option<Arc<LevelEnvironment>>,
  /// Game state on the level, taken by the loop.
  pub state: GameState,
  /// Plays the sounds the loop chose.
  pub sound_cues: GameSoundCues,
  /// Camera effects over the actor's drawn view.
  pub(crate) camera_effects: GameCameraEffectsConfig,
  /// The HUD's crosshair.
  pub(crate) crosshair: GameCrosshairConfig,
  /// Tree controls, under the player bindings.
  pub controls: GameControls,
  /// Looks of online objects, used by presentation to place them in the level.
  pub object_visuals: Arc<GameObjectVisuals>,
  /// The player's first-person hands and weapon, drawn by presentation.
  pub(crate) player_hud: Arc<GamePlayerHud>,
  /// Loop command source and watcher: live and unwatched unless the request records or replays. The loop starter sets
  /// whom it wakes.
  pub loop_session: LoopSession<GameState>,
  /// Requested recording, so presentation can name the file; `None` for a live session.
  pub recording: Option<GameRecordingRequest>,
  /// Level name from the request.
  pub level: String,
  /// Reads the levels the game moves to.
  pub levels: GameLevelLoader,
}

impl GameSession {
  /// Maximum simulation config issue lines logged before the rest are only counted.
  const LOGGED_ISSUES: usize = 10;

  /// Opens what `request` asks from `spawn` with the run's `host`: the actor's level, the new game, level physics and
  /// navigation grid, read in parallel on `pool` with each stage reported to `progress`.
  ///
  /// # Errors
  ///
  /// Returns an error for a recording that cannot be written or does not read, or an unreadable level, config or
  /// collision.
  pub(crate) fn open(
    request: &GameLoadRequest,
    host: Arc<GameHost>,
    spawn: GameSpawnStart,
    pool: &ThreadPool,
    progress: &GameLoadProgress,
  ) -> XrfResult<Self> {
    let GameLoadSource::New { seed } = request.game;
    // Kept apart from the spawn, which the new game's read takes.
    let level_name: &str = &spawn.level.name.clone();
    let started: Instant = Instant::now();
    // First, so a recording that cannot be written or does not read stops the load before the level is read.
    let recorder: Option<GameRecorder> = match &request.recording {
      Some(GameRecordingRequest::Record(file)) => Some(GameRecorder::create(file, &GameRecordingHeader::of(request))?),
      _ => None,
    };
    let replay: Option<GameReplay> = match &request.recording {
      Some(GameRecordingRequest::Replay(file)) => Some(GameReplay::read(file)?),
      _ => None,
    };

    log::info!("New game seed {seed}; start {} {seed} starts the same game", spawn.name);

    let tree: &GameFileSystem = host.get_file_system();
    // The level's physics and the player's material sounds both read the game materials.
    let materials: &GameMtlFile = host.get_materials();
    let configs: &GameConfigs = host.get_configs();
    // The level, the new game and the level's physics read different files and share nothing until the state is put
    // together, so each reads on the pool at once.
    let mut level: Option<XrfResult<GameLevel>> = None;
    let mut start: Option<XrfResult<GameStart>> = None;
    let mut physics: Option<XrfResult<PhysicsWorld>> = None;
    let mut navigation_grid: Option<XrfResult<Option<NavigationGrid>>> = None;

    pool.scope(|scope| {
      scope.spawn(|_| {
        level = Some(progress.run(GameLoadStage::Level, || {
          xrf_profiler::scope!("load level");
          GameLevel::open(tree, level_name, pool)
        }));
      });
      scope.spawn(|_| {
        start = Some(progress.run(GameLoadStage::Game, || {
          xrf_profiler::scope!("load new game");
          Self::read_start(tree, configs, spawn, seed)
        }));
      });
      scope.spawn(|_| {
        physics = Some(progress.run(GameLoadStage::Physics, || {
          xrf_profiler::scope!("load physics");
          GameLevelLoader::read_physics(tree, level_name, materials)
        }));
      });
      // Read well inside the collision's time, so it reports under no stage of its own.
      scope.spawn(|_| {
        xrf_profiler::scope!("load navigation grid");
        navigation_grid = Some(GameLevelLoader::read_navigation_grid(tree, level_name));
      });
    });

    let unread = || XrfError::new_internal_error("a part of the level was not read");
    let level: GameLevel = level.ok_or_else(unread)??;
    let start: GameStart = start.ok_or_else(unread)??;
    let physics: PhysicsWorld = physics.ok_or_else(unread)??;
    let navigation_grid: Option<NavigationGrid> = navigation_grid.ok_or_else(unread)??;
    let source: Arc<dyn WorldLevelSource> = Arc::new(pool.install(|| {
      xrf_profiler::scope!("load level source");
      LevelRenderSource::new(
        Arc::clone(level.get_snapshot()),
        Arc::clone(tree.get_host()),
        host.get_audio().clone(),
      )
    }));
    let sound_cues: GameSoundCues = GameSoundCues::new(start.player_config.step_volume, start.player_config.hud_volume);
    let sound_table: MaterialSoundTable =
      MaterialSoundTable::of_materials(materials, MaterialSoundTable::ACTOR_MATERIAL);
    let camera_effects: GameCameraEffectsConfig = GameCameraEffectsConfig::read(tree, start.player_config.head_bob)?;
    let data: &AlifeData = start.alife.get_data();
    let locomotion: Arc<LocomotionConfig> = Arc::new(start.locomotion);
    let all_ladders: Arc<GameLadders> = Arc::new(start.ladders);
    let ladders: Arc<[MovementLadder]> = all_ladders.get(start.graph_level);
    let levels: GameLevelLoader = GameLevelLoader::new(Arc::clone(&host), Arc::clone(&data.graph), all_ladders);
    let patrol_routes: PatrolRoutes = PatrolRoutes::new(
      Arc::clone(&data.patrols),
      Arc::clone(&data.graph),
      Arc::clone(&locomotion),
    );
    let (weapons, hands) = GameWeaponConfigs::read(configs, &*source);
    let hit_boxes: HitBoxCache = Self::read_hit_boxes(&start.objects, (&source, materials), pool);
    let weapons: Arc<WeaponConfigs> = Arc::new(weapons);
    let player_hud: Arc<GamePlayerHud> = Arc::new(GamePlayerHud::new(Arc::clone(&weapons), hands));
    let mut state: GameState = GameState {
      world: GameWorld {
        objects: start.objects,
        player: start.player,
        random: RandomStreams::new(seed),
      },
      progress: GameProgress {
        time: GameTime::new(start.clock),
        alife: start.alife,
      },
      static_data: GameStaticData {
        hit_boxes,
        configs: Some(Arc::clone(host.get_configs())),
      },
      level: GameLevelState {
        physics,
        graph_level: start.graph_level,
        navigation_grid,
        ladders,
        entered: 0,
      },
      hooks: start.hooks,
      movement: Movement::new(
        level.get_start_camera(),
        request.mode,
        MovementModes {
          fly: FlyMode::default(),
          walk: start.player_config.walk,
        },
      )
      .with_materials(Arc::new(CollisionMaterials::of_materials(materials))),
      stamina: Stamina::new(start.player_config.stamina),
      inventory: start.inventory,
      weapons: Weapons::new(Arc::clone(&weapons)),
      ballistics: Ballistics::new(start.ballistics, Arc::new(BulletMaterials::of_materials(materials))),
      health: Health::new(Arc::new(start.health)),
      material_sounds: MaterialSounds::new(Arc::new(sound_table), start.material_sounds),
      patrol_routes,
      formation_slots: FormationSlots::new(Arc::clone(&locomotion)),
      navigation: Navigation::default(),
      creature_motions: CreatureMotions::new((Arc::new(start.gaits), Arc::new(start.death_motions))),
      bodies: CreatureBodies::default(),
      locomotion: Locomotion::new(locomotion),
    };

    // Movement starts at the level's camera; the actor is stood where the spawn placed it before the loop publishes its
    // first frame, so every frame counts the start alike and none is drawn as stood anew.
    if !state.teleport_player() {
      return Err(XrfError::new_internal_error(format!(
        "the game holds no record of its player {}",
        state.world.player
      )));
    }

    let loop_session: LoopSession<GameState> = Self::open_loop_session(request, recorder, replay, &levels)?;

    log::info!("Level '{level_name}' opened in {:.1?}", started.elapsed());

    Ok(Self {
      host,
      environment: level.get_environment().cloned(),
      source,
      state,
      sound_cues,
      camera_effects,
      crosshair: start.player_config.crosshair,
      controls: start.controls,
      object_visuals: Arc::new(start.object_visuals),
      player_hud,
      loop_session,
      recording: request.recording.clone(),
      level: level_name.to_owned(),
      levels,
    })
  }

  /// Creates the loop session `request` asks for: recorded by `recorder`, `replay` checked against its digests with
  /// each level it enters built by `levels`, or live and unwatched. It starts under the developer pause when the
  /// request says so.
  ///
  /// # Errors
  ///
  /// Returns an error for a level the replay enters that does not build.
  fn open_loop_session(
    request: &GameLoadRequest,
    recorder: Option<GameRecorder>,
    replay: Option<GameReplay>,
    levels: &GameLevelLoader,
  ) -> XrfResult<LoopSession<GameState>> {
    let session: LoopSession<GameState> = match (recorder, replay) {
      (Some(recorder), _) => LoopSession {
        observer: Some(Box::new(recorder)),
        ..LoopSession::default()
      },
      (None, Some(replay)) => replay.into_session(|name| levels.load(name))?,
      (None, None) => LoopSession::default(),
    };

    Ok(LoopSession {
      paused_by: request.is_paused.then_some(GamePauseReason::DEVELOPER),
      ..session
    })
  }

  /// Logs up to [`Self::LOGGED_ISSUES`] of `issues` under `subject`, and the count of the rest.
  fn log_issues<T: Display>(subject: &str, issues: impl ExactSizeIterator<Item = T>) {
    let count: usize = issues.len();

    for issue in issues.take(Self::LOGGED_ISSUES) {
      log::warn!("{subject}: {issue}");
    }

    if count > Self::LOGGED_ISSUES {
      log::warn!("{subject}: {} more issues", count - Self::LOGGED_ISSUES);
    }
  }

  /// The hitbox cache over the level `source`'s skeletons, its bone materials named by `materials`' ids, with the
  /// visual of every creature `objects` holds online read at once on `pool`, so the first steps read none.
  fn read_hit_boxes(
    objects: &ObjectRegistry,
    (source, materials): (&Arc<dyn WorldLevelSource>, &GameMtlFile),
    pool: &ThreadPool,
  ) -> HitBoxCache {
    let started: Instant = Instant::now();
    let mut hit_boxes: HitBoxCache = HitBoxCache::new(
      Arc::new(GameSkeletonSource {
        source: Arc::clone(source),
      }),
      materials
        .materials
        .iter()
        .filter_map(|material| Some((material.name.clone(), u16::try_from(material.id).ok()?)))
        .collect(),
    );
    let visuals: Vec<&str> = objects
      .get_online()
      .iter()
      .filter(|(id, _)| objects.get_creatures().get(*id).is_some())
      .filter_map(|(id, _)| Some(&*objects.get_visuals().get(id)?.name))
      .collect();

    pool.install(|| {
      xrf_profiler::scope!("load hit boxes");
      hit_boxes.prefetch(visuals);
    });

    let (read, unread): (usize, usize) = hit_boxes.count();

    log::info!(
      "{read} visuals of online creatures read for their bodies, {unread} unread, in {:.1?}",
      started.elapsed()
    );

    hit_boxes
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

  /// Creates every hook point the game systems declare, each holding its system default until a script replaces it.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when two systems declare one point.
  pub(crate) fn create_hooks() -> XrfResult<HookRegistry> {
    let mut hooks: HookRegistry = HookRegistry::default();

    AlifeHooks::register(&mut hooks)?;
    CharacterHooks::register(&mut hooks)?;
    HealthHooks::register(&mut hooks)?;
    MovementHooks::register(&mut hooks)?;
    SoundHooks::register(&mut hooks)?;
    WeaponHooks::register(&mut hooks)?;

    Ok(hooks)
  }

  /// Reads what a new game starts with besides player movement from `start` and the run's `configs` on `tree`: spawn
  /// objects and simulation start squads including the player, and A-Life from the tree `[alife]` over the spawn graph
  /// and simulation configs. The game starts on the actor's level with every draw keyed by `seed`.
  fn read_start(
    tree: &GameFileSystem,
    configs: &GameConfigs,
    start: GameSpawnStart,
    seed: u64,
  ) -> XrfResult<GameStart> {
    let GameSpawnStart {
      spawn,
      mut objects,
      player,
      level,
      ..
    } = start;
    let level_name: &str = &level.name;
    let graph_level: Option<u8> = Some(level.id);
    let mut issues: ConfigIssues = ConfigIssues::default();
    let GameAlifeConfig { settings, clock } = configs.read_alife(&mut issues);
    let player_config: GamePlayerConfig = configs.read_player_config(&mut issues);
    let material_sounds: MaterialSoundsConfig = configs.read_material_sounds(&mut issues);
    let ballistics: BallisticsConfig = configs.read_ballistics(&mut issues);
    let health: HealthConfigs = HealthConfigs::read(configs.get_system());
    let locomotion: LocomotionConfig = LocomotionConfig::read(configs.get_system(), &mut issues);
    let mut inventory: Inventory = Inventory::new(
      InventoryConfig::read(configs.get_system(), &mut issues),
      Arc::new(ItemConfigs::read(configs.get_system())),
    );
    let controls: GameControls = configs.read_controls(&mut issues)?;

    log::info!("Locomotion: {} creature sections walk", locomotion.len());
    let read: Instant = Instant::now();
    let characters: Characters = configs.read_characters(&mut issues);

    log::info!(
      "Characters: {} specific characters and {} profiles, read in {:.1?}",
      characters.get_characters().len(),
      characters.get_profiles().len(),
      read.elapsed()
    );
    Self::log_issues("Config", issues.iter());

    log::info!(
      "A-Life switches objects online within {} m and offline beyond {} m, every {:?}; the day starts at {:.0} s \
       past midnight, {} game seconds a second",
      settings.get_online_distance(),
      settings.get_offline_distance(),
      settings.get_update_interval(),
      clock.start_time,
      clock.factor
    );

    let poses: GameIdlePoses = GameIdlePoses::new();
    let spawn_visuals: GameObjectVisuals = GameObjectVisuals::of_spawn(&spawn.placed, &objects, configs, &poses);
    let ladders: GameLadders = GameLadders::of_spawn(&spawn.placed);
    let custom_data: SpawnIdIndex<(u16, String)> = GameSupplies::index_custom_data(&spawn.placed);
    let data: AlifeData = Self::read_alife_data(configs, spawn);
    let hooks: HookRegistry = Self::create_hooks()?;
    let picker: SimulationCharacters<'_> = SimulationCharacters {
      characters: &characters,
      hooks: &hooks,
      engine: tree.get_engine().engine,
      seed,
    };
    let picked: Instant = Instant::now();
    // The spawn's traders are registered before the start squads are made, each picking as it is.
    let spawn_issues: Vec<String> = picker.pick_all(&mut objects);

    log::info!(
      "The spawn's {} traders picked their specific characters, {} issues, in {:.1?}",
      objects.get_traders().len(),
      spawn_issues.len(),
      picked.elapsed()
    );
    Self::log_issues("Characters", spawn_issues.iter());

    let created: Instant = Instant::now();
    let report: SimulationStartReport = SimulationStart {
      config: &data.simulation,
      graph: &data.graph,
      patrols: &data.patrols,
      hooks: &hooks,
      characters: &picker,
      seed,
    }
    .create(&mut objects);
    let on_level: usize = graph_level.map_or(0, |level| {
      objects
        .get_groups()
        .iter()
        .filter(|(id, _)| objects.get_level(*id) == Some(level))
        .count()
    });

    log::info!(
      "New game starts {} squads of {} members, {on_level} squads on '{level_name}', {} issues, in {:.1?}",
      report.squads,
      report.members,
      report.issues.len(),
      created.elapsed()
    );
    Self::log_issues("Start", report.issues.iter());

    let supplied: Instant = Instant::now();
    // Every stalker and trader registered, spawned or started, is made with its supplies.
    let (made, supply_issues): (usize, Vec<String>) = GameSupplies {
      configs,
      characters: &characters,
      custom_data: &custom_data,
      graph: &data.graph,
      seed,
    }
    .give((&mut objects, &mut inventory), player);

    log::info!(
      "Stalkers and traders are made with {made} items, {} issues, in {:.1?}",
      supply_issues.len(),
      supplied.elapsed()
    );
    Self::log_issues("Supplies", supply_issues.iter());

    // Built once the start squads exist and are dressed, as their members' looks are the visuals their records wear.
    let creature_visuals: Vec<GameObjectVisual> = GameCreatureVisuals::list(&objects, &spawn_visuals, &poses);
    let gaits: CreatureGaits = Self::read_gaits(&locomotion);
    let death_motions: CreatureDeathMotions = Self::read_death_motions(configs.get_system(), &locomotion);
    let object_visuals: GameObjectVisuals = spawn_visuals.extended(creature_visuals).walked(&objects, &gaits);

    log::info!(
      "{} of the game's objects can stand drawn, {} traders of {} specific characters",
      object_visuals.count(),
      objects.get_traders().len(),
      objects.get_used_characters().len()
    );

    Ok(GameStart {
      objects,
      player,
      alife: Alife::new(settings, data),
      clock,
      hooks,
      graph_level,
      ladders,
      player_config,
      material_sounds,
      ballistics,
      health,
      locomotion,
      gaits,
      death_motions,
      inventory,
      controls,
      object_visuals,
    })
  }

  /// Builds the A-Life input: spawn graph and patrols, and simulation configs from `configs` for the spawn smart
  /// terrains.
  fn read_alife_data(configs: &GameConfigs, spawn: GameSpawn) -> AlifeData {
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

    Self::log_issues("Simulation", simulation.get_issues().iter());

    AlifeData {
      graph: Arc::new(spawn.graph),
      patrols: Arc::new(spawn.patrols),
      simulation: Arc::new(simulation),
    }
  }
}
