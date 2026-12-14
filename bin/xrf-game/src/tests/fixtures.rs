use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use uuid::Uuid;
use xrf_audio::{AudioEngineParts, AudioEngineSettings, AudioEvent, AudioServer};
use xrf_build_info::build_info;
use xrf_character::{CharacterFileKind, CharacterFinding, Characters};
use xrf_engine_target::XrayEngine;
use xrf_error::{XrfError, XrfResult};
use xrf_game_alife::AlifeConfig;
use xrf_game_animation::{AnimationConfig, CreatureGait, CreatureGaits};
use xrf_game_attributes::AttributeRegistry;
use xrf_game_ballistics::{BallisticsConfig, BulletMaterials};
use xrf_game_body::HitBoxCache;
use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_collision::fixtures::fixture_shells::FixtureShells;
use xrf_game_collision::{CreatureShapes, Obstacles, ShellCache};
use xrf_game_combat::ViewState;
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_death::{BodyReleaseConfig, DeathLootConfig};
use xrf_game_effects::EffectDefinitions;
use xrf_game_graph::{GameGraph, GamePatrols};
use xrf_game_health::{CreatureVisualConfigs, HealthConfigs};
use xrf_game_inventory::{InventoryConfig, InventoryMut};
use xrf_game_loop::{GameLoop, LoopClock, LoopFrame, LoopObserver, LoopPace, LoopSession, LoopStepper};
use xrf_game_movement::{
  MovementCamera, MovementConfig, MovementInputState, MovementMode, Mover, WalkMode, WalkStance,
};
use xrf_game_navigation::{LocomotionConfig, NavigationConfig, NavigationGrid};
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching, ObjectTeleports};
use xrf_game_overlay::OverlayViewClick;
use xrf_game_settings::{GameSettings, GameSettingsStore};
use xrf_game_sound::MaterialSoundsConfig;
use xrf_game_vitals::{MetabolismConfig, StaminaConfig};
use xrf_game_weapons::WeaponHand;
use xrf_game_world::{GameWorld, RandomStreams};
use xrf_gamemtl::GameMtlFile;
use xrf_level::{LevelAiHeader, LevelAiNode, LevelAiNodes, LevelAiVersion, LevelCformFace, LevelCformGeometry};
use xrf_logging::{LogFilter, LogLevels};
use xrf_math::glam::Vec3;
use xrf_math::{Aabb, Vector3d};
use xrf_physics::{PhysicsLevel, PhysicsWorld};
use xrf_renderer_contract::{RenderCapture, RenderMemoryReport, RenderPick};
use xrf_spawn::{
  ClsId, GraphEdge, GraphHeader, GraphLevel, GraphVertex, Patrol, PatrolLink, PatrolPoint, SpawnGraphsChunk,
  SpawnPatrolsChunk, U32Bytes,
};
use xrf_world::{WorldMusicCommand, WorldSceneSound, WorldWeatherPlay, WorldWeatherReport, WorldWeatherTransition};

use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_play::GameConsolePlay;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::console::game_console::GameConsole;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::devtools::game_panels::GamePanels;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::input::game_window_input::GameWindowInput;
use crate::phase::game_channels::GameChannels;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::read::game_camera_reading::GameCameraReading;
use crate::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::read::presentation_status::game_presentation_status_game::GamePresentationStatusGame;
use crate::read::presentation_status::game_presentation_status_tools::GamePresentationStatusTools;
use crate::read::presentation_status::game_presentation_status_view::GamePresentationStatusView;
use crate::record::game_recorder::GameRecorder;
use crate::record::game_recording_file::GameRecordingFile;
use crate::record::game_recording_header::GameRecordingHeader;
use crate::render::game_frame_times::GameFrameTimes;
use crate::render::game_memory_view::GameMemoryView;
use crate::render::game_pick_view::GamePickView;
use crate::run::game_flow_stage::GameFlowStage;
use crate::save::game_save_codec::GameSaveCodec;
use crate::save::game_save_context::GameSaveContext;
use crate::screenshot::file::game_screenshot_name::GameScreenshotName;
use crate::screenshot::file::game_screenshot_place::GameScreenshotPlace;
use crate::screenshot::file::game_screenshot_time::GameScreenshotTime;
use crate::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::screenshot::game_screenshot_job::GameScreenshotJob;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::screenshot::game_screenshot_metadata::GameScreenshotMetadata;
use crate::screenshot::game_screenshot_saved::GameScreenshotSaved;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::script::script_callbacks::ScriptCallbacks;
use crate::sound::game_sound_view::GameSoundView;
use crate::spawn::game_custom_data::GameCustomData;
use crate::state::game_command::GameCommand;
use crate::state::game_frame::GameFrame;
use crate::state::game_inventory_frame::GameInventoryFrame;
use crate::state::game_level_entry::GameLevelEntry;
use crate::state::game_level_state::GameLevelState;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;
use crate::state::game_stores::GameStores;
use crate::state::game_weapon_frame::GameWeaponFrame;
use crate::time::game_clock::GameClock;
use crate::time::game_time::GameTime;
use crate::timing::game_main_times::GameMainTimes;
use crate::view::game_camera_manager::GameCameraManager;
use crate::view::game_view_target::GameViewTarget;
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_view::GameWeatherView;

/// Counter of commands taken per tick, as a recording writes them, so a test checks that it sent the loop nothing to
/// record.
pub(crate) struct CommandCount(pub Arc<AtomicUsize>);

impl LoopObserver<GameState> for CommandCount {
  fn on_commands(&mut self, _: u64, commands: &[GameCommand]) {
    self.0.fetch_add(commands.len(), Ordering::Relaxed);
  }

  fn on_step(&mut self, _: &LoopStepper<GameState>) {}

  fn on_restore(&mut self, _: u64, _: &LoopStepper<GameState>) {}
}

/// Unchanged camera manager for lends that read nothing of it.
pub(crate) static ACTOR_VIEW: LazyLock<Arc<GameCameraManager>> =
  LazyLock::new(|| Arc::new(GameCameraManager::default()));

/// Empty overlay set for lends that read nothing of it.
pub(crate) static NOTHING_DRAWN: BTreeSet<GameDrawKind> = BTreeSet::new();

/// Main thread times with nothing timed, for lends.
pub(crate) static UNTIMED: LazyLock<GameMainTimes> = LazyLock::new(GameMainTimes::default);

/// Empty A-Life history for lends that read nothing of it.
pub(crate) static NOTHING_TOLD: LazyLock<GameAlifeHistory> = LazyLock::new(GameAlifeHistory::default);

/// View double that plays and reports no weather, picks nothing and shows no level to hear.
pub(crate) struct StubView;

impl GameWeatherView for StubView {
  fn play_weather(&self, _: WorldWeatherPlay, _: WorldWeatherTransition) {}

  fn play_weather_effect(&self, _: Option<&str>) {}

  fn get_weather_report(&self) -> Option<WorldWeatherReport> {
    None
  }
}

impl GamePickView for StubView {
  fn pick(&self, _: OverlayViewClick) -> Receiver<XrfResult<RenderPick>> {
    let (reply, answer) = mpsc::channel();

    // The receiver holds the answer whatever becomes of the sender.
    let _ = reply.send(Ok(RenderPick { frame: 0, hit: None }));

    answer
  }
}

impl GameMemoryView for StubView {
  fn describe_memory(&self) -> Receiver<Option<RenderMemoryReport>> {
    let (reply, answer) = mpsc::channel();

    // The receiver holds the answer whatever becomes of the sender.
    let _ = reply.send(None);

    answer
  }
}

impl GameSoundView for StubView {
  fn report_sound(&self) -> Option<WorldSceneSound> {
    None
  }

  fn play_music(&self, _: &WorldMusicCommand) -> bool {
    false
  }
}

/// Creates a panel lend with no game, stub views, no click, nothing inspected and no memory read, over `settings` and
/// `frame_times`, for a test to override fields.
pub(crate) fn create_lent<'a>(
  settings: &'a GameSettingsStore,
  frame_times: &'a Mutex<GameFrameTimes>,
) -> GamePanelContext<'a> {
  GamePanelContext {
    settings,
    frame_times,
    weather_view: &StubView,
    pick_view: &StubView,
    memory_view: &StubView,
    sound_view: &StubView,
    game_loop: None,
    pace: None,
    weather: None,
    audio: None,
    alife_history: None,
    frame_report: None,
    device: None,
    click: None,
    inspected: None,
    process_memory: None,
    main_times: &UNTIMED,
    items: None,
    item_icons: None,
    now: Instant::now(),
  }
}

/// Creates the loop frame of `tick` at 9:00, factor ten, camera at the origin, ten game milliseconds per elapsed tick.
pub(crate) fn latest_frame(tick: u64) -> LoopFrame<GameFrame> {
  LoopFrame {
    tick,
    restores: 0,
    state: GameFrame {
      camera: MovementCamera::default(),
      view: ViewState::default(),
      teleports: ObjectTeleports::default(),
      held: MovementInputState::default(),
      feet: Vec3::ZERO,
      mode: MovementMode::Fly,
      stance: WalkStance::Standing,
      lean: 0.0,
      control: 0.0,
      gait: None,
      ground: None,
      time_of_day: 9.0 * 3600.0,
      elapsed: tick * 10,
      time_factor: 10.0,
      poses: Vec::new(),
      level_entered: 0,
      graph_level: Some(LEVEL),
      player: ObjectId::of_index(0),
      active_item: None,
      weapon: None,
      condition: None,
      inventory: GameInventoryFrame::default(),
      searchable: Vec::new(),
      looked_at: None,
    },
  }
}

/// Creates the running game status: `zaton`, seed 7, running, cycle `w_clear1`, no frame yet, live and not recording.
pub(crate) fn presentation_status_game() -> GamePresentationStatusGame {
  GamePresentationStatusGame {
    level: String::from("zaton"),
    seed: 7,
    sim_state: LoopPace::Running,
    weather_cycle: Some(String::from("w_clear1")),
    latest: None,
    previous: None,
    record_path: None,
    replay_path: None,
    is_replaying: false,
  }
}

/// Creates a presentation status now with `game` played or none, the menu then showing: actor view without a camera,
/// nothing drawn, normal picture, tools off and window input playing.
pub(crate) fn presentation_status(game: Option<GamePresentationStatusGame>) -> GamePresentationStatus {
  GamePresentationStatus {
    at: Instant::now(),
    flow: if game.is_some() {
      GameFlowStage::Playing
    } else {
      GameFlowStage::Menu
    },
    is_menu_open: game.is_none(),
    game,
    view: GamePresentationStatusView {
      view_target: GameViewTarget::Actor,
      camera: None,
      drawn: BTreeSet::new(),
      debug_view: GameDebugView::Final,
    },
    tools: GamePresentationStatusTools::default(),
    is_window_input: true,
    is_background: false,
    is_drawn_hidden: false,
  }
}

/// Creates the play lend for a console line over `settings`, `panels` and `window_input`, with nothing timed and a game
/// played.
pub(crate) fn lend_play<'a>(
  settings: &'a mut GameSettingsStore,
  panels: &'a mut GamePanels,
  window_input: &'a mut GameWindowInput,
) -> GameConsolePlay<'a> {
  GameConsolePlay {
    settings,
    panels,
    window_input,
    main_times: &UNTIMED,
    flow: GameFlowStage::Playing,
    levels: Vec::new(),
  }
}

/// Creates the game console with log commands from the default rules, installed nowhere.
pub(crate) fn console() -> GameConsole {
  GameConsole::new(Arc::new(LogLevels::new(LogFilter::without_directives())))
}

/// Runs `line` in `console` with default settings, panels and window input, plus `game_loop` with still weather and
/// music and `camera_manager` when it runs.
pub(crate) fn run_line(
  console: &mut GameConsole,
  game_loop: Option<&GameLoop<GameState>>,
  camera_manager: &Arc<GameCameraManager>,
  line: &str,
) -> ConsoleReply {
  let mut settings: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let mut panels: GamePanels = GamePanels::default();
  let mut window_input: GameWindowInput = GameWindowInput::default();
  let mut weather: GameWeather = GameWeather::default();
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  console.execute(
    lend_play(&mut settings, &mut panels, &mut window_input),
    game_loop.map(|game_loop| GameConsoleGame {
      game_loop,
      alife_history: &NOTHING_TOLD,
      weather: GameConsoleWeather {
        weather: &mut weather,
        view: &StubView,
      },
      music: GameConsoleMusic { view: &StubView },
      frame_times: &frame_times,
      camera_manager,
    }),
    line,
  )
}

/// Polls `reply` until answered, as play does each frame, failing after five seconds.
pub(crate) fn wait_line(reply: &mut ConsoleReply) -> ConsoleAnswer {
  let deadline: Instant = Instant::now() + Duration::from_secs(5);

  loop {
    if let Some(answer) = reply.try_answer(Instant::now()) {
      return answer.clone();
    }

    assert!(Instant::now() < deadline, "the reply never came");
    std::thread::sleep(Duration::from_millis(1));
  }
}

/// Starts a loop stepping `state` in `session` at the game rate from now.
pub(crate) fn start_loop(state: GameState, session: LoopSession<GameState>) -> GameLoop<GameState> {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);

  GameLoop::start(LoopStepper::new(clock.get_step(), state), clock, session).expect("the loop starts")
}

/// Creates an audio server playing to no device, its control thread answering as in the game.
pub(crate) fn silent_audio() -> AudioServer {
  let AudioEngineParts { engine, .. } = AudioEngineParts::new(AudioEngineSettings::default());

  AudioServer::start_on(engine, None, |_: AudioEvent| {}).expect("the audio control starts")
}

/// Level of the test objects, which the game plays.
pub(crate) const LEVEL: u8 = 108;

/// Level the test spawn places the player on, different from the played level, so the start teleport moves the player
/// there.
pub(crate) const SPAWN_LEVEL: u8 = 12;

/// Count of stalkers in the field.
pub(crate) const STALKERS: u16 = 50;

/// Returns the player object id, after the field of stalkers.
pub(crate) fn player_id() -> ObjectId {
  ObjectId::of_index(u32::from(STALKERS))
}

/// Returns an AK-74 drawn and idle as a frame shows it: 27 of 30 rounds loaded, 90 carried, in `fire_mode`.
pub(crate) fn drawn_rifle(fire_mode: Option<i8>) -> GameWeaponFrame {
  GameWeaponFrame {
    hand: WeaponHand::new(ObjectId::of_index(7), String::from("wpn_ak74")),
    now: 0,
    rounds: 27,
    magazine_size: 30,
    ammo: Some(String::from("ammo_5.45x39_fmj")),
    carried: 90,
    fire_mode,
    dispersion: 0.0,
    recoil: (0.0, 0.0),
  }
}

pub(crate) fn record(name: String, class: ClsId, position: Vec3, spawn_id: u16) -> ObjectRecord {
  ObjectRecord {
    section: String::from("stalker"),
    name,
    class,
    position,
    direction: Vec3::Z,
    game_vertex: Some(0),
    level_vertex: Some(0),
    story_id: None,
    spawn_id,
    switching: ObjectSwitching::ByDistance,
  }
}

/// Creates a new game on a field of objects every 20 m along `+z` on one level, with the player teleported there from
/// the spawn level, flying at the origin looking along them, in an empty physics world.
pub(crate) fn state() -> GameState {
  state_in(PhysicsWorld::new().expect("a world"))
}

/// Creates the same new game flying at the origin over `physics`'s level.
pub(crate) fn state_in(physics: PhysicsWorld) -> GameState {
  state_on(physics, Mover::new(MovementCamera::default(), MovementMode::Fly))
}

/// Creates the same new game on foot: the player standing at the origin of a 400 m floor at `y = 0`, looking along the
/// field.
pub(crate) fn walking_state() -> GameState {
  let eye: f32 = WalkMode::default().get_eye_height(WalkStance::Standing);

  state_on(
    floor(),
    Mover::new(
      MovementCamera::looking_at(Vec3::new(0.0, eye, 0.0), Vec3::new(0.0, eye, 1.0)),
      MovementMode::Walk,
    ),
  )
}

fn state_on(physics: PhysicsWorld, mover: Mover) -> GameState {
  let mut objects: ObjectRegistry = ObjectRegistry::default();

  for index in 0..STALKERS {
    objects.create(
      record(
        format!("stalker_{index}"),
        ClsId::AiStlS,
        Vec3::new(0.0, 0.0, f32::from(index) * 20.0),
        index,
      ),
      Some(LEVEL),
    );
  }

  let player: Option<ObjectId> = objects.create(
    record(
      String::from("actor"),
      ClsId::SActor,
      Vec3::new(-500.0, 0.0, -500.0),
      STALKERS,
    ),
    Some(SPAWN_LEVEL),
  );

  assert_eq!(player, Some(player_id()));

  let mut state: GameState = GameState {
    world: GameWorld {
      objects,
      player: player_id(),
      random: RandomStreams::new(7),
      stores: GameStores::of_player(player_id(), mover),
    },
    progress: GameProgress {
      time: GameTime::new(GameClock::default()),
    },
    static_data: GameStaticData {
      movement: MovementConfig::default(),
      stamina: StaminaConfig::default(),
      metabolism: MetabolismConfig::default(),
      inventory: InventoryConfig::default(),
      items: Arc::default(),
      hit_boxes: HitBoxCache::new(Arc::new(FixtureSkeletons::of_fixture()), BTreeMap::new()),
      shells: ShellCache::new(Arc::new(FixtureShells::of_fixture())),
      creature_shapes: CreatureShapes::default(),
      configs: None,
      weapons: Arc::default(),
      ballistics: BallisticsConfig::default(),
      bullet_materials: BulletMaterials::default(),
      health: HealthConfigs::default(),
      health_visuals: CreatureVisualConfigs::default(),
      attributes: AttributeRegistry::default(),
      effects: EffectDefinitions::default(),
      animation: AnimationConfig::default(),
      navigation: NavigationConfig::default(),
      alife: AlifeConfig::default(),
      sound_table: Arc::default(),
      material_sounds: MaterialSoundsConfig::default(),
      death_loot: DeathLootConfig::default(),
      body_release: BodyReleaseConfig::default(),
      custom_data: GameCustomData::default(),
      characters: Arc::default(),
      engine: XrayEngine::default(),
    },
    level: GameLevelState {
      name: String::from("floor"),
      physics,
      obstacles: Obstacles::default(),
      graph_level: Some(LEVEL),
      navigation_grid: None,
      identity: 0,
      ladders: Arc::from([]),
      entered: 0,
    },
    channels: GameChannels::default(),
    hooks: ResolvedHooks::default(),
    script_callbacks: ScriptCallbacks::default(),
  };

  assert!(state.teleport_player(), "the player's record");

  state
}

/// Patrol the patrol state's stalker walks: a fork by stalker 1, whose two ends each lead back.
pub(crate) const PATROL: &str = "walk";

/// Stalker the patrol state walks, 20 m along the field.
pub(crate) fn walker_id() -> ObjectId {
  ObjectId::of_index(1)
}

/// Creates the test game with patrol `walk` on its level by stalker 1, every stalker a living creature walking at 1.1
/// m/s, and stalker 1 online.
pub(crate) fn patrol_state() -> GameState {
  let mut state: GameState = state();
  let point = |name: &str, x: f32, z: f32| PatrolPoint {
    name: String::from(name),
    position: Vector3d::new(x, 0.0, z),
    flags: 0,
    level_vertex_id: 40,
    game_vertex_id: 0,
  };
  let patrols: GamePatrols = GamePatrols::of_spawn(&SpawnPatrolsChunk {
    patrols: vec![Patrol {
      name: String::from(PATROL),
      points: vec![
        point("wp00", 2.0, 20.0),
        point("wp01", 2.0, 26.0),
        point("wp02", -3.0, 24.0),
      ],
      links: vec![
        PatrolLink {
          index: 0,
          links: vec![(1, 1.0), (2, 1.0)],
        },
        PatrolLink {
          index: 1,
          links: vec![(0, 1.0)],
        },
        PatrolLink {
          index: 2,
          links: vec![(0, 1.0)],
        },
      ],
    }],
  });
  let mut issues: ConfigIssues = ConfigIssues::default();
  let config: Arc<LocomotionConfig> = Arc::new(LocomotionConfig::read(
    &ConfigFile::parse(
      "system.ltx",
      "[stalker]\nmovement_speeds = speeds\n[speeds]\nfree_stand_walk_forward = 1.1\nfree_stand_run_forward = 3.0\n",
    )
    .expect("the test system.ltx reads"),
    &mut issues,
  ));
  let objects: &mut ObjectRegistry = &mut state.world.objects;

  for index in 0..u32::from(STALKERS) {
    objects.set_creature(ObjectId::of_index(index), ObjectCreature { health: 1.0 });
  }

  objects.bring_online(walker_id(), 0);
  state.static_data.navigation = NavigationConfig {
    locomotion: config,
    patrols: Arc::new(patrols),
    graph: Arc::new(graph()),
  };
  state.static_data.animation = AnimationConfig {
    gaits: Arc::new(CreatureGaits::new(BTreeMap::from([(
      String::from("stalker"),
      CreatureGait {
        walk_speed: 1.1,
        run_speed: 3.0,
      },
    )]))),
    deaths: Arc::default(),
  };

  state
}

/// Creates a navigation grid of one-metre cells under the patrol state's patrol, x from -5 to 5 and z from 15 to 30,
/// flat at `height` in thousandths of a metre, each node linked across its four sides.
pub(crate) fn navigation_grid(height: u16) -> NavigationGrid {
  const NO_LINK: u32 = (1 << 23) - 1;
  let (columns, rows): (u32, u32) = (11, 16);
  let index = |column: u32, row: u32| {
    if column < columns && row < rows {
      column * rows + row
    } else {
      NO_LINK
    }
  };
  let nodes: Vec<LevelAiNode> = (0..columns)
    .flat_map(|column| (0..rows).map(move |row| (column, row)))
    .map(|(column, row)| LevelAiNode {
      links: [
        column.checked_sub(1).map_or(NO_LINK, |left| index(left, row)),
        index(column, row + 1),
        index(column + 1, row),
        row.checked_sub(1).map_or(NO_LINK, |back| index(column, back)),
      ],
      high_cover: [0; 4],
      low_cover: [0; 4],
      plane: Vector3d::new(0.0, 1.0, 0.0).to_compressed_normal(),
      packed_xz: column * rows + row,
      packed_y: height,
      light: 0,
    })
    .collect();
  let header: LevelAiHeader = LevelAiHeader {
    version: LevelAiVersion::CsCop as u32,
    count: nodes.len() as u32,
    size: 1.0,
    size_y: 65.535,
    bounds: Aabb {
      min: Vector3d::new(-5.0, 0.0, 15.0),
      max: Vector3d::new(5.0, 65.535, 30.0),
    },
    guid: Uuid::nil(),
  };
  let packed: LevelAiNodes = LevelAiNodes::from_nodes(LevelAiVersion::CsCop, &nodes).expect("the test nodes pack");

  NavigationGrid::new(header, packed).expect("the test grid reads")
}

/// Squad of the squad state, created after the player.
pub(crate) fn squad_id() -> ObjectId {
  ObjectId::of_index(u32::from(STALKERS) + 1)
}

/// Members of the squad state's squad in order: the walker, its commander, then stalkers 2 and 3.
pub(crate) fn squad_members() -> [ObjectId; 3] {
  [walker_id(), ObjectId::of_index(2), ObjectId::of_index(3)]
}

/// Creates the patrol state with the walker leading an online squad of [`squad_members`].
pub(crate) fn squad_state() -> GameState {
  let mut state: GameState = patrol_state();
  let objects: &mut ObjectRegistry = &mut state.world.objects;
  let squad: Option<ObjectId> = objects.create(
    ObjectRecord {
      section: String::from("squad"),
      switching: ObjectSwitching::Group,
      ..record(
        String::from("squad"),
        ClsId::OnOffS,
        Vec3::new(0.0, 0.0, 20.0),
        STALKERS + 1,
      )
    },
    Some(LEVEL),
  );

  assert_eq!(squad, Some(squad_id()));
  assert!(objects.form_group(squad_id(), None));

  for member in squad_members() {
    assert!(objects.join_group(squad_id(), member));
  }

  objects.bring_online(squad_id(), 0);

  state
}

/// Where the test graph arrives on the next level, [`NEXT_LEVEL`], in that level's space.
pub(crate) const ARRIVAL: Vec3 = Vec3::new(30.0, 4.0, -7.0);

/// Graph level joined to the test level by the test graph's one edge.
pub(crate) const NEXT_LEVEL: u8 = LEVEL + 1;

/// AI map node of the test graph's arrival vertex.
pub(crate) const ARRIVAL_NODE: u32 = 7;

/// Creates the test game over the test graph, from whose vertex on the test level an edge leads to [`ARRIVAL`] on
/// [`NEXT_LEVEL`].
pub(crate) fn travel_state() -> GameState {
  let mut state: GameState = state();

  give_travel_graph(&mut state);

  state
}

/// Gives `state` the test graph, the player's record stood on it anew.
pub(crate) fn give_travel_graph(state: &mut GameState) {
  state.static_data.navigation = NavigationConfig {
    graph: Arc::new(graph()),
    ..NavigationConfig::default()
  };
  assert!(state.teleport_player(), "the player's record");
}

/// Builds level `name` as a replay's loader does: the next level of the test graph.
pub(crate) fn load_next_level(name: &str) -> XrfResult<GameLevelEntry> {
  assert_eq!(name, "jupiter", "the level the recording entered");

  Ok(next_level(Some(NEXT_LEVEL), None))
}

/// Creates the next level's state, entered as the level is built beside the loop.
pub(crate) fn next_level(graph_level: Option<u8>, navigation_grid: Option<NavigationGrid>) -> GameLevelEntry {
  GameLevelEntry {
    level: GameLevelState {
      name: String::from("jupiter"),
      physics: PhysicsWorld::new().expect("a world"),
      obstacles: Obstacles::default(),
      graph_level,
      navigation_grid,
      identity: 0,
      ladders: Arc::from([]),
      entered: 0,
    },
  }
}

/// Creates a game graph of a vertex at the origin of the test level and one at [`ARRIVAL`] on [`NEXT_LEVEL`], joined
/// by a kilometre-long edge.
fn graph() -> GameGraph {
  let vertex = |level_id: u8, level_point: Vec3, game_x: f32, level_vertex_id: u32| GraphVertex {
    level_point: Vector3d::new(level_point.x, level_point.y, level_point.z),
    game_point: Vector3d::new(game_x, 0.0, 0.0),
    level_id,
    level_vertex_id,
    vertex_type: U32Bytes(0, 0, 0, 0),
    edges_offset: 0,
    level_points_offset: 0,
    edges_count: 1,
    level_points_count: 0,
  };
  let level = |id: u8, name: &str| GraphLevel {
    name: String::from(name),
    offset: Vector3d::new(0.0, 0.0, 0.0),
    id,
    section: format!("level_{name}"),
    guid: Uuid::nil(),
  };
  let mut graphs: SpawnGraphsChunk = SpawnGraphsChunk {
    header: GraphHeader {
      version: 10,
      vertices_count: 0,
      edges_count: 0,
      points_count: 0,
      guid: Uuid::nil(),
      levels_count: 0,
    },
    levels: vec![level(LEVEL, "zaton"), level(NEXT_LEVEL, "jupiter")],
    vertices: vec![
      vertex(LEVEL, Vec3::ZERO, 0.0, 0),
      vertex(NEXT_LEVEL, ARRIVAL, 1000.0, ARRIVAL_NODE),
    ],
    edges: vec![
      GraphEdge {
        game_vertex_id: 1,
        distance: 1000.0,
      },
      GraphEdge {
        game_vertex_id: 0,
        distance: 1000.0,
      },
    ],
    points: Vec::new(),
    cross_tables: Vec::new(),
  };

  graphs.derive_layout().expect("the test graph lays out");

  GameGraph::of_spawn(&graphs).expect("the test graph reads")
}

/// Creates the metadata of a `kind` shot on `zaton` at tick 597 with no frame reported: every field set, or null when
/// unknown.
pub(crate) fn screenshot_metadata(kind: GameScreenshotKind) -> GameScreenshotMetadata {
  GameScreenshotMetadata {
    kind: kind.get_name(),
    level: Some(String::from("zaton")),
    taken_at_utc: String::from("2026-11-30T13:03:22.250Z"),
    game_absent: None,
    tick: Some(597),
    time_of_day: Some(String::from("09:00")),
    time_of_day_s: Some(32_400.0),
    time_factor: Some(10.0),
    game_elapsed_ms: Some(5_970),
    seed: Some(7),
    is_paused: Some(true),
    is_replaying: Some(false),
    weather_cycle: Some(String::from("w_clear1")),
    view: "free",
    camera: Some(GameCameraReading::of(&MovementCamera::default())),
    is_developer_layer_shown: kind.is_tools(),
    drawn: vec![GameDrawKind::Squads.get_name()],
    is_drawn_shown: kind.is_tools(),
    debug_view: "off",
    drawn_width_px: None,
    drawn_height_px: None,
    render_width_px: None,
    render_height_px: None,
    antialiasing: None,
    frame_report_absent: Some("the renderer reported no frame yet"),
    version: "0.1.0",
    build_profile: "debug",
  }
}

/// Creates a `kind` screenshot job filed at `place` on `zaton` at 14:03:22 on 30 November 2026, asked now, with its
/// frame and answer channels.
pub(crate) fn screenshot_job(kind: GameScreenshotKind, place: GameScreenshotPlace) -> GameScreenshotJobFixture {
  let (frame, frame_taken): (Sender<XrfResult<RenderCapture>>, Receiver<XrfResult<RenderCapture>>) = mpsc::channel();
  let (reply, answer): (Sender<GameScreenshotAnswer>, Receiver<GameScreenshotAnswer>) = mpsc::channel();

  GameScreenshotJobFixture {
    job: GameScreenshotJob {
      frame: frame_taken,
      name: GameScreenshotName {
        place,
        time: SCREENSHOT_TIME,
        level: Some(String::from("zaton")),
      },
      metadata: screenshot_metadata(kind),
      asked: Instant::now(),
      reply,
    },
    frame,
    answer,
  }
}

/// 14:03:22 on 30 November 2026 on the machine clock.
pub(crate) const SCREENSHOT_TIME: GameScreenshotTime = GameScreenshotTime {
  year: 2026,
  month: 11,
  day: 30,
  hour: 14,
  minute: 3,
  second: 22,
};

/// Screenshot job with the channels a test drives it by.
pub(crate) struct GameScreenshotJobFixture {
  /// Job for the writer.
  pub job: GameScreenshotJob,
  /// Frame sender the test answers as the renderer would.
  pub frame: Sender<XrfResult<RenderCapture>>,
  /// Answer receiver the writer answers on.
  pub answer: Receiver<GameScreenshotAnswer>,
}

/// Screenshot a console line asked of play: kind and filing place.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GameScreenshotAskedFixture {
  /// Picture content.
  pub kind: GameScreenshotKind,
  /// Filing place.
  pub place: GameScreenshotPlace,
}

/// Creates a saved `kind` screenshot on `zaton`, 3840 by 2160 pixels.
pub(crate) fn screenshot_saved(kind: GameScreenshotKind) -> GameScreenshotSaved {
  GameScreenshotSaved {
    path: PathBuf::from("screenshots").join("ss_2026-11-30_14-03-22_(zaton).png"),
    width_px: 3840,
    height_px: 2160,
    size_bytes: 14_123_456,
    metadata: serde_json::to_value(screenshot_metadata(kind)).expect("the metadata as JSON"),
  }
}

/// Creates a `width` by `height` frame readback with red as column and green as row, as the renderer answers it.
pub(crate) fn screenshot_frame(width: u32, height: u32) -> RenderCapture {
  RenderCapture {
    width,
    height,
    pixels: (0..height)
      .flat_map(|row| (0..width).flat_map(move |column| [column as u8, row as u8, 128, 255]))
      .collect(),
    frame: 42,
  }
}

/// Returns an emptied directory for test `name` under the system temporary directory.
pub(crate) fn temporary_directory(name: &str) -> PathBuf {
  let directory: PathBuf = std::env::temp_dir().join(format!("xrf-game-{name}-{}", std::process::id()));
  let _ = fs::remove_dir_all(&directory);

  directory
}

/// Polls `answer` until the writer answers, failing after `wait`.
pub(crate) fn wait_screenshot(answer: &Receiver<GameScreenshotAnswer>, wait: Duration) -> GameScreenshotAnswer {
  answer.recv_timeout(wait).expect("the writer answers within its wait")
}

/// Creates a world with a 400 m floor at `y = 0`, its two faces wound clockwise from above as X-Ray winds them.
fn floor() -> PhysicsWorld {
  let corner = |x: f32, z: f32| Vector3d { x, y: 0.0, z };
  let face = |vertices: [u32; 3]| LevelCformFace {
    vertices,
    material: 0,
    is_shadow_suppressed: false,
    is_wallmark_suppressed: false,
    sector: 0,
  };
  let geometry: LevelCformGeometry = LevelCformGeometry::new(
    vec![
      corner(-200.0, -200.0),
      corner(-200.0, 200.0),
      corner(200.0, 200.0),
      corner(200.0, -200.0),
    ],
    vec![face([0, 2, 1]), face([0, 3, 2])],
  )
  .expect("a floor");
  let materials: GameMtlFile = GameMtlFile::new(Vec::new(), Vec::new());

  PhysicsWorld::with_level(&PhysicsLevel::of_cform(&geometry, &materials).expect("the floor")).expect("a world")
}

/// Reads `characters` and `profiles` as a tree's `character_desc` and `npc_profile` files, including nothing.
pub(crate) fn characters(characters: &str, profiles: &str) -> Arc<Characters> {
  let mut read: Characters = Characters::default();
  let mut no_include = |path: &str| -> XrfResult<Vec<u8>> { Err(XrfError::not_found(path)) };
  let findings: Vec<CharacterFinding> = [
    ("character_desc.xml", characters, CharacterFileKind::Characters),
    ("npc_profile.xml", profiles, CharacterFileKind::Profiles),
  ]
  .into_iter()
  .flat_map(|(path, source, kind)| read.read_bytes(path, source.as_bytes(), kind, &mut no_include))
  .collect();

  assert!(findings.is_empty(), "{findings:?}");

  Arc::new(read)
}

/// Lends `game`'s inventory for a change at its current tick, beside the registry the change writes.
pub(crate) fn edit_inventory(game: &mut GameState) -> (InventoryMut<'_>, &mut ObjectRegistry) {
  let inventory: InventoryMut<'_> = InventoryMut {
    config: &game.static_data.inventory,
    items: &game.static_data.items,
    stores: &mut game.world.stores.inventory,
    tick: game.progress.time.get_tick(),
  };

  (inventory, &mut game.world.objects)
}

/// Creates the codec a walking state's session saves with, as a recorder keeps its loads.
pub(crate) fn save_codec() -> GameSaveCodec {
  GameSaveCodec {
    context: Arc::new(GameSaveContext::new(
      String::from("all"),
      &walking_state().static_data,
      &build_info!(),
    )),
  }
}

/// Creates a recorder of the walk to `file`, starting as `header` says, keeping its loads as a walking state saves.
pub(crate) fn recorder(file: &Path, header: &GameRecordingHeader) -> GameRecorder {
  GameRecorder::new(
    GameRecordingFile::create(file, header).expect("the recording starts"),
    save_codec(),
  )
}
