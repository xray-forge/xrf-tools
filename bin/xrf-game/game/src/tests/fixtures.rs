use std::collections::BTreeSet;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Instant;

use xrf_audio::{AudioEngineParts, AudioEngineSettings, AudioEvent, AudioServer};
use xrf_error::XrfResult;
use xrf_game_alife::{Alife, AlifeData, AlifeHooks, AlifeSettings};
use xrf_game_developer::DeveloperViewClick;
use xrf_game_movement::{Movement, MovementCamera, MovementMode, MovementModes, WalkMode, WalkStance};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching};
use xrf_game_settings::GameSettingsStore;
use xrf_gamemtl::GameMtlFile;
use xrf_level::{LevelCformFace, LevelCformGeometry};
use xrf_logging::{LogFilter, LogLevels};
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_physics::{PhysicsLevel, PhysicsWorld};
use xrf_renderer::RenderPick;
use xrf_spawn::ClsId;
use xrf_world::{WorldMusicCommand, WorldSceneSound, WorldWeatherPlay, WorldWeatherReport, WorldWeatherTransition};

use crate::console::game_console::GameConsole;
use crate::developer::game_panel_lent::GamePanelLent;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::render::game_frame_times::GameFrameTimes;
use crate::render::game_pick_view::GamePickView;
use crate::sound::game_sound_view::GameSoundView;
use crate::state::game_level_state::GameLevelState;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;
use crate::time::game_clock::GameClock;
use crate::time::game_time::GameTime;
use crate::view::game_viewpoint::GameViewpoint;
use crate::weather::game_weather_view::GameWeatherView;

/// A viewpoint following the actor that no test changes, for what a lend needs and reads nothing of.
pub(crate) static ACTOR_VIEW: LazyLock<GameViewpoint> = LazyLock::new(GameViewpoint::default);

/// Nothing drawn into the view, for what a lend needs and reads nothing of.
pub(crate) static NOTHING_DRAWN: BTreeSet<GameDrawKind> = BTreeSet::new();

/// A view that plays no weather and reports none, draws nothing a pick meets and shows no level to hear, for what asks
/// nothing of it.
pub(crate) struct StillView;

impl GameWeatherView for StillView {
  fn play_weather(&self, _: WorldWeatherPlay, _: WorldWeatherTransition) {}

  fn play_weather_effect(&self, _: Option<&str>) {}

  fn get_weather_report(&self) -> Option<WorldWeatherReport> {
    None
  }
}

impl GamePickView for StillView {
  fn pick(&self, _: DeveloperViewClick) -> Receiver<XrfResult<RenderPick>> {
    let (reply, answer) = mpsc::channel();

    // The receiver holds the answer whatever becomes of the sender.
    let _ = reply.send(Ok(RenderPick { frame: 0, hit: None }));

    answer
  }
}

impl GameSoundView for StillView {
  fn report_sound(&self) -> Option<WorldSceneSound> {
    None
  }

  fn play_music(&self, _: &WorldMusicCommand) -> bool {
    false
  }
}

/// What a build lends the panels with no game running, the views still, no click, nothing inspected and no memory read,
/// over `settings` and `frame_times`, at the instant it is made: what a test spreads its own fields over.
pub(crate) fn create_lent<'a>(
  settings: &'a GameSettingsStore,
  frame_times: &'a Mutex<GameFrameTimes>,
) -> GamePanelLent<'a> {
  GamePanelLent {
    settings,
    frame_times,
    weather_view: &StillView,
    pick_view: &StillView,
    sound_view: &StillView,
    game_loop: None,
    weather: None,
    audio: None,
    frame_report: None,
    click: None,
    inspected: None,
    process_memory: None,
    now: Instant::now(),
  }
}

/// The game's console, its log commands setting levels started from the default rules and installed nowhere.
pub(crate) fn console() -> GameConsole {
  GameConsole::new(Arc::new(LogLevels::new(LogFilter::without_directives())))
}

/// An audio server playing to no device, its control thread answering as the game's does.
pub(crate) fn silent_audio() -> AudioServer {
  let AudioEngineParts { engine, .. } = AudioEngineParts::new(AudioEngineSettings::default());

  AudioServer::start_on(engine, None, |_: AudioEvent| {}).expect("the audio control starts")
}

/// The level the tests' objects stand on.
pub(crate) const LEVEL: u8 = 108;

/// How many stalkers stand in the field.
pub(crate) const STALKERS: u16 = 50;

/// The player's object, past the field of stalkers.
pub(crate) fn player_id() -> ObjectId {
  ObjectId::of_index(u32::from(STALKERS))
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

/// A new game on a field of objects every 20 m along `+z` on one level, the player flying at the origin looking along
/// them, in a physics world holding nothing.
pub(crate) fn state() -> GameState {
  state_on(
    PhysicsWorld::new().expect("a world"),
    Movement::new(
      MovementCamera::default(),
      MovementMode::default(),
      MovementModes::default(),
    ),
  )
}

/// The same new game on foot: the player standing at the origin of a floor at `y = 0`, 400 m across, looking along
/// the field.
pub(crate) fn walking_state() -> GameState {
  let eye: f32 = WalkMode::default().get_eye_height(WalkStance::Standing);

  state_on(
    floor(),
    Movement::new(
      MovementCamera::looking_at(Vec3::new(0.0, eye, 0.0), Vec3::new(0.0, eye, 1.0)),
      MovementMode::Walk,
      MovementModes::default(),
    ),
  )
}

fn state_on(physics: PhysicsWorld, movement: Movement) -> GameState {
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
    record(String::from("actor"), ClsId::SActor, Vec3::ZERO, STALKERS),
    Some(LEVEL),
  );

  assert_eq!(player, Some(player_id()));

  GameState {
    progress: GameProgress {
      seed: 7,
      time: GameTime::new(GameClock::default()),
      objects,
      alife: Alife::new(AlifeSettings::default(), AlifeData::default()),
      player: player_id(),
    },
    level: GameLevelState {
      physics,
      graph_level: Some(LEVEL),
    },
    movement,
    hooks: AlifeHooks::of_defaults().expect("A-Life's hooks"),
  }
}

/// A world holding a floor at `y = 0`, 400 m across, its two faces wound as X-Ray winds them: clockwise from above.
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
