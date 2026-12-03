use std::fmt::Display;
use std::sync::Arc;
use std::time::Instant;

use rayon::ThreadPool;
use xrf_character::Characters;
use xrf_error::{XrfError, XrfResult};
use xrf_game_alife::{Alife, AlifeData, AlifeHooks};
use xrf_game_config::{ConfigIssues, ConfigSource};
use xrf_game_hooks::HookRegistry;
use xrf_game_loop::LoopSession;
use xrf_game_movement::{FlyMode, Movement, MovementModes};
use xrf_game_navigation::{FormationSlots, Locomotion, LocomotionConfig, Navigation, NavigationGrid, PatrolRoutes};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching};
use xrf_game_simulation::{
  CharacterHooks, SimulationCharacters, SimulationConfig, SimulationStart, SimulationStartReport, SmartSpawn,
};
use xrf_gamemtl::GameMtlFile;
use xrf_level::{LevelAiFile, LevelAiNodes, LevelCformGeometry};
use xrf_level_source::{LevelAudio, LevelEnvironment, LevelRenderSource, LevelSource};
use xrf_math::glam::Vec3;
use xrf_physics::{PhysicsLevel, PhysicsWorld};
use xrf_spawn::ClsId;
use xrf_world::WorldLevelSource;

use crate::host::game_alife_config::GameAlifeConfig;
use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::host::game_player_config::GamePlayerConfig;
use crate::input::game_controls::GameControls;
use crate::level::game_level::GameLevel;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::record::game_recorder::GameRecorder;
use crate::record::game_recording_header::GameRecordingHeader;
use crate::record::game_replay::GameReplay;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::game_spawn::GameSpawn;
use crate::session::game_start::GameStart;
use crate::sound::game_footsteps::GameFootsteps;
use crate::sound::game_sound::GameSound;
use crate::state::game_level_state::GameLevelState;
use crate::state::game_pause_reason::GamePauseReason;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;
use crate::time::game_time::GameTime;
use crate::visual::game_creature_visuals::GameCreatureVisuals;
use crate::visual::game_idle_poses::GameIdlePoses;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// Everything a load opens before the loop steps: the host (tree, configs, materials, audio server), the world level
/// source and the game state. It knows nothing of the window, render thread or loop.
pub struct GameSession {
  pub host: GameHost,
  /// Level source for the world.
  pub source: Arc<dyn WorldLevelSource>,
  /// Level environment for weather presentation; `None` when it does not read.
  pub environment: Option<Arc<LevelEnvironment>>,
  /// Game state on the level, taken by the loop.
  pub state: GameState,
  /// Player footsteps, played by presentation from loop frames.
  pub footsteps: GameFootsteps,
  /// Tree controls, under the player bindings.
  pub controls: GameControls,
  /// Looks of online objects, used by presentation to place them in the level.
  pub object_visuals: Arc<GameObjectVisuals>,
  /// Loop command source and watcher: live and unwatched unless the request records or replays. The loop starter sets
  /// whom it wakes.
  pub loop_session: LoopSession<GameState>,
  /// Requested recording, so presentation can name the file; `None` for a live session.
  pub recording: Option<GameRecordingRequest>,
  /// Level name from the request.
  pub level: String,
}

impl GameSession {
  /// Maximum simulation config issue lines logged before the rest are only counted.
  const LOGGED_ISSUES: usize = 10;

  /// Opens what `request` asks on the mounted `tree`: level, game, level physics and navigation grid, read in parallel
  /// on `pool` with each stage reported to `progress`.
  ///
  /// # Errors
  ///
  /// Returns an error for a level the tree lacks (listing the levels it has) or an unreadable level, spawn, config or
  /// collision.
  pub(crate) fn open(
    request: &GameLoadRequest,
    tree: GameFileSystem,
    pool: &ThreadPool,
    progress: &GameLoadProgress,
  ) -> XrfResult<Self> {
    let GameLoadSource::New { seed } = request.game;
    let level_name: &str = &request.level;
    let started: Instant = Instant::now();
    // First, so a recording that cannot be written or does not read stops the load before the level is read.
    let loop_session: LoopSession<GameState> = Self::open_loop_session(request)?;

    log::info!("New game seed {seed}; --seed {seed} starts the same game");

    // The level's physics and the player's footsteps both read the game materials.
    let materials: GameMtlFile = tree.read_materials()?;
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
          GameLevel::open(&tree, level_name, pool)
        }));
      });
      scope.spawn(|_| {
        start = Some(progress.run(GameLoadStage::Game, || {
          xrf_profiler::scope!("load new game");
          Self::read_start(&tree, level_name, seed)
        }));
      });
      scope.spawn(|_| {
        physics = Some(progress.run(GameLoadStage::Physics, || {
          xrf_profiler::scope!("load physics");
          Self::read_physics(&tree, level_name, &materials)
        }));
      });
      // Read well inside the collision's time, so it reports under no stage of its own.
      scope.spawn(|_| {
        xrf_profiler::scope!("load navigation grid");
        navigation_grid = Some(Self::read_navigation_grid(&tree, level_name));
      });
    });

    let unread = || XrfError::new_unexpected_error("a part of the level was not read");
    let level: GameLevel = level.ok_or_else(unread)??;
    let start: GameStart = start.ok_or_else(unread)??;
    let physics: PhysicsWorld = physics.ok_or_else(unread)??;
    let navigation_grid: Option<NavigationGrid> = navigation_grid.ok_or_else(unread)??;
    let audio: LevelAudio = {
      xrf_profiler::scope!("load audio");
      GameSound::start()?
    };
    let source: Arc<dyn WorldLevelSource> = Arc::new(pool.install(|| {
      xrf_profiler::scope!("load level source");
      LevelRenderSource::new(
        Arc::clone(level.get_snapshot()),
        Arc::clone(tree.get_host()),
        audio.clone(),
      )
    }));
    let footsteps: GameFootsteps = GameFootsteps::of_materials(&materials, start.player_config.step_volume, seed);
    let data: &AlifeData = start.alife.get_data();
    let locomotion: Arc<LocomotionConfig> = Arc::new(start.locomotion);
    let patrol_routes: PatrolRoutes = PatrolRoutes::new(
      Arc::clone(&data.patrols),
      Arc::clone(&data.graph),
      Arc::clone(&locomotion),
    );
    let mut state: GameState = GameState {
      progress: GameProgress {
        seed,
        time: GameTime::new(start.clock),
        objects: start.objects,
        alife: start.alife,
        player: start.player,
      },
      level: GameLevelState {
        physics,
        graph_level: start.graph_level,
        navigation_grid,
      },
      hooks: start.hooks,
      movement: Movement::new(
        level.get_start_camera(),
        request.mode,
        MovementModes {
          fly: FlyMode::default(),
          walk: start.player_config.walk,
        },
      ),
      patrol_routes,
      formation_slots: FormationSlots::new(Arc::clone(&locomotion)),
      navigation: Navigation::default(),
      locomotion: Locomotion::new(locomotion),
    };

    // The spawn stands the actor where its own level puts it, which need not be the level opened; teleported before
    // the loop publishes its first frame, so every frame counts the start alike and none is drawn as stood anew.
    if !state.teleport_player() {
      return Err(XrfError::new_unexpected_error(format!(
        "the game holds no record of its player {}",
        state.progress.player
      )));
    }

    log::info!("Level '{level_name}' opened in {:.1?}", started.elapsed());

    Ok(Self {
      host: GameHost::new(tree, start.configs, materials, audio),
      environment: level.get_environment().cloned(),
      source,
      state,
      footsteps,
      controls: start.controls,
      object_visuals: Arc::new(start.object_visuals),
      loop_session,
      recording: request.recording.clone(),
      level: level_name.to_owned(),
    })
  }

  /// Creates the loop session `request` asks for: recorded, replayed with digest checks, or live and unwatched. It
  /// starts under the developer pause when the request says so.
  fn open_loop_session(request: &GameLoadRequest) -> XrfResult<LoopSession<GameState>> {
    let session: LoopSession<GameState> = match &request.recording {
      None => LoopSession::default(),
      Some(GameRecordingRequest::Record(file)) => LoopSession {
        observer: Some(Box::new(GameRecorder::create(file, &GameRecordingHeader::of(request))?)),
        ..LoopSession::default()
      },
      Some(GameRecordingRequest::Replay(file)) => GameReplay::read(file)?.into_session(),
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

  /// Creates every hook point the game systems declare, each holding its system default until a script replaces it.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when two systems declare one point.
  pub(crate) fn create_hooks() -> XrfResult<HookRegistry> {
    let mut hooks: HookRegistry = HookRegistry::default();

    AlifeHooks::register(&mut hooks)?;
    CharacterHooks::register(&mut hooks)?;

    Ok(hooks)
  }

  /// Reads what a new game starts with besides player movement: spawn objects and simulation start squads including the
  /// player, and A-Life from the tree `[alife]` over the spawn graph and simulation configs. The game starts on
  /// `level_name` with every draw keyed by `seed`.
  fn read_start(tree: &GameFileSystem, level_name: &str, seed: u64) -> XrfResult<GameStart> {
    let started: Instant = Instant::now();
    let spawn: GameSpawn = tree.read_spawn()?;
    let mut objects: ObjectRegistry = ObjectRegistry::of_spawn(&spawn.placed);
    let graph_level: Option<u8> = spawn.graph.find_level(level_name).map(|level| level.id);
    let on_level: usize = graph_level.map_or(0, |level| objects.count_on_level(level));

    log::info!(
      "New game holds {} of the spawn's {} objects, {on_level} on '{level_name}', {} skipped, on a graph of {} vertices \
       and {} edges, read in {:.1?}",
      objects.get_records().len(),
      spawn.placed.total,
      spawn.placed.skipped.len(),
      spawn.graph.len(),
      spawn.graph.count_edges(),
      started.elapsed()
    );

    for skipped in spawn.placed.skipped.iter().take(5) {
      log::warn!("Spawn object {} skipped: {}", skipped.index, skipped.reason);
    }

    let player: ObjectId = Self::find_player(&mut objects)?;
    let opened: Instant = Instant::now();
    let configs: GameConfigs = tree.open_configs()?;

    log::info!("Configs opened, system.ltx resolved, in {:.1?}", opened.elapsed());

    let mut issues: ConfigIssues = ConfigIssues::default();
    let GameAlifeConfig { settings, clock } = configs.read_alife(&mut issues);
    let player_config: GamePlayerConfig = configs.read_player_config(&mut issues);
    let locomotion: LocomotionConfig = LocomotionConfig::read(configs.get_system(), &mut issues);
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
    let spawn_visuals: GameObjectVisuals = GameObjectVisuals::of_spawn(&spawn.placed, &objects, &configs, &poses);
    let data: AlifeData = Self::read_alife_data(&configs, spawn);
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

    // Built once the start squads exist, as their members' looks come from their sections and characters.
    let creature_visuals: Vec<GameObjectVisual> = GameCreatureVisuals::list(
      &objects,
      configs.get_system().get_ltx(),
      &characters,
      &spawn_visuals,
      &poses,
    );
    let object_visuals: GameObjectVisuals = spawn_visuals.extended(creature_visuals);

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
      player_config,
      locomotion,
      controls,
      configs,
      object_visuals,
    })
  }

  /// Finds the player object: the spawn actor, as X-Ray spawns it for a new game, or a new one when the spawn has none.
  ///
  /// # Errors
  ///
  /// Returns an error when the object id space is exhausted.
  fn find_player(objects: &mut ObjectRegistry) -> XrfResult<ObjectId> {
    if let Some((id, _)) = objects
      .get_records()
      .iter()
      .find(|(_, record)| record.class == ClsId::SActor)
    {
      return Ok(id);
    }

    log::warn!("The spawn holds no actor; the game makes one for the player");

    objects
      .create(
        ObjectRecord {
          section: String::from("actor"),
          name: String::from("actor"),
          class: ClsId::SActor,
          position: Vec3::ZERO,
          direction: Vec3::ZERO,
          game_vertex: None,
          level_vertex: None,
          story_id: None,
          spawn_id: ObjectRecord::NO_SPAWN_ID,
          switching: ObjectSwitching::ByDistance,
        },
        None,
      )
      .ok_or_else(|| XrfError::new_unexpected_error("no object id is left for the player"))
  }

  /// Reads the physics world of `level_name` with a mesh per game material. It takes a second or two for a large level,
  /// so it is built in parallel with the rest.
  fn read_physics(tree: &GameFileSystem, level_name: &str, materials: &GameMtlFile) -> XrfResult<PhysicsWorld> {
    let started: Instant = Instant::now();
    let collision: LevelCformGeometry = tree.read_collision(level_name)?;
    let level: PhysicsLevel = PhysicsLevel::of_cform(&collision, materials)?;
    let world: PhysicsWorld = PhysicsWorld::with_level(&level)?;

    log::info!(
      "Physics: '{level_name}' has {} faces, {} passable left out, {} too thin dropped, built in {:.1?}",
      collision.get_faces().len(),
      level.get_passable(),
      level.get_dropped(),
      started.elapsed()
    );

    Ok(world)
  }

  /// Reads the navigation grid of `level_name` from its AI map (`levels\<name>\level.ai`), as the level viewer reads
  /// it for drawing; `None` for a level without one.
  ///
  /// # Errors
  ///
  /// Returns an error when the map is present but unreadable.
  fn read_navigation_grid(tree: &GameFileSystem, level_name: &str) -> XrfResult<Option<NavigationGrid>> {
    let started: Instant = Instant::now();
    let source: LevelSource = LevelSource::Asset {
      logical_path: format!("{}\\{level_name}", LevelSource::LEVELS_DIRECTORY),
    };
    let Some(bytes) = source.read_optional_file(&tree.search()?, LevelAiFile::FILE_NAME)? else {
      log::info!("Navigation grid: '{level_name}' has no AI map, so creatures walk toward their targets' heights");

      return Ok(None);
    };
    let (file, nodes): (LevelAiFile, LevelAiNodes) = LevelAiFile::read_with_nodes_from_bytes(bytes)
      .map_err(|error| source.create_read_error(LevelAiFile::FILE_NAME, &error))?;
    let grid: NavigationGrid = NavigationGrid::new(file.header, nodes)
      .map_err(|error| source.create_read_error(LevelAiFile::FILE_NAME, &error))?;

    log::info!(
      "Navigation grid: '{level_name}' has {} AI map nodes, {:.1} MB kept, read in {:.1?}",
      grid.get_node_count(),
      grid.get_size() as f64 / 1_048_576.0,
      started.elapsed()
    );

    Ok(Some(grid))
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
