//! Helpers the tests share: a tree a test writes, mounted as a run's host, with the spawn's start built in memory and
//! the requests that open games from it, the smallest level files a level's read takes, the recorded walk, and the
//! check of a pinned digest with its fields.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use uuid::{Uuid, uuid};
use xrf_chunk::ChunkWriter;
use xrf_error::XrfResult;
use xrf_game_contract::{MovementAction, MovementHeading, MovementInputKind};
use xrf_game_graph::{GameGraph, GameGraphLevel, GamePatrols};
use xrf_game_movement::{MovementCamera, MovementInput, MovementMode};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_gamemtl::GameMtlFile;
use xrf_job::parallel::ThreadPool;
use xrf_job::testing::create_test_pool;
use xrf_level::{
  LevelCformFile, LevelCformGeometry, LevelCformHeader, LevelGeomFile, LevelHeaderChunk, LevelShadersChunk,
  LevelVisualsChunk,
};
use xrf_math::glam::Vec3;
use xrf_spawn::{ClsId, SpawnPlacedObjects};
use xrf_testing::{GeneratedResources, GeneratedTree};

use crate::fixtures::fixture_states::{
  LEVEL, fixture_visuals, floor_geometry, graph_named, player_id, record, test_build,
};
use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::session::game_level_session::GameLevelSession;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::game_session::GameSession;
use crate::session::game_session_opening::GameSessionOpening;
use crate::session::game_session_parts::GameSessionParts;
use crate::session::read::game_session_read::GameSessionRead;
use crate::session::read::game_session_read_context::GameSessionReadContext;
use crate::session::read::game_session_read_observer::GameSessionReadObserver;
use crate::session::read::game_session_read_stage::GameSessionReadStage;
use crate::spawn::game_spawn::GameSpawn;
use crate::spawn::game_spawn_start::GameSpawnStart;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::digest::game_state_digests::GameStateDigests;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_control_command::GameControlCommand;
use crate::state::game_rules::GameRules;
use crate::state::game_world_command::GameWorldCommand;

/// `system.ltx` of the tree: empty. The configs open only where it resolves, and a new game reads each section and file
/// it lacks as Call of Pripyat's or xrf-engine's defaults, each an issue logged.
pub(crate) const SYSTEM: &str = "";

/// Name the tree's one level has in the game graph, and of its directory under `levels`.
pub(crate) const LEVEL_NAME: &str = "floor";

/// Name the graph gives the level its one edge leads to, which the tree holds no files for.
pub(crate) const NEXT_LEVEL_NAME: &str = "beyond";

/// Spawn name the requests ask for and the recordings name.
pub(crate) const SPAWN: &str = "test";

/// GUID of the spawn the games open from.
pub(crate) const SPAWN_GUID: Uuid = uuid!("5b0c1c2e-4f63-4c1a-9d2b-7e3f7a1d0c41");

/// GUID of another spawn, a recording of which no game of [`SPAWN_GUID`] replays.
pub(crate) const OTHER_SPAWN_GUID: Uuid = uuid!("c7d2a9e0-31b4-4e8f-a6c5-0b9d8e7f6a52");

/// Seed of every game the tests open.
pub(crate) const SEED: u64 = 7;

/// Where the spawn places the actor on the floor, off the graph's vertex at the origin, and where the level starts the
/// camera.
pub(crate) const START: Vec3 = Vec3::new(3.0, 0.0, 4.0);

/// Digest of the new game of [`spawn_start`] at its tick 0, opened from an [`OpeningTree`] or from text configs alike. A
/// change to what a new game reads from its configs and spawn, to how the state is built from it, or to digested data
/// moves it, and recordings made before part from
/// this build at their first digest: record again the replays kept to check the game against, then set the new digest
/// here.
pub(crate) const OPENED: &str = "44ade883051bb3b2";

/// Each field's value in the game the opening opens, which tells a moved [`OPENED`] where it moved.
pub(crate) const OPENED_FIELDS: &str = "
  tick e754364a
  world.objects.records 20c6f9ad
  world.objects.creatures e754364a
  world.objects.ammo e754364a
  world.objects.items e754364a
  world.objects.weapons e754364a
  world.objects.boxes e754364a
  world.objects.schedules e754364a
  world.objects.groups e754364a
  world.objects.members e754364a
  world.objects.traders e754364a
  world.objects.visuals e754364a
  world.objects.used_characters e754364a
  world.objects.online e754364a
  world.objects.teleports 41bb2531
  world.objects.cuts 41bb2531
  world.objects.levels 27a5cdb0
  world.objects.parents e754364a
  world.objects.children e754364a
  world.objects.on_level 8bb85795
  world.objects.ids 427fd724
  world.player e754364a
  world.random.seed 9c1d4b81
  world.stores.intents 4f9e4e8d
  world.stores.movers 146ee4bd
  world.stores.stamina e6444024
  world.stores.inventory d22eedd7
  world.stores.weapons 0d8078d5
  world.stores.bullets e754364a
  world.stores.health 479166a0
  world.stores.attributes e754364a
  world.stores.effects e754364a
  world.stores.views 065ecc4c
  world.stores.attacks e754364a
  world.stores.scripts 479166a0
  world.stores.last_steps e754364a
  world.stores.navigation 01c0ed0b
  world.stores.alife bbe13be6
  world.stores.animation 479166a0
  world.stores.bodies dbfa2a37
  world.stores.corpses e754364a
  progress.time.clock 07de0e47
  progress.time.elapsed e754364a
  progress.time.tick e754364a
  rules.difficulty 27d9dcee
  level.graph_level daef44ee
  level.entered ec8a6283
";

/// A tree the test wrote, mounted as a run's host, with the pool a game opens on, where its recordings go and what its
/// reads told of their stages.
pub(crate) struct OpeningTree {
  pub(crate) root: PathBuf,
  pub(crate) host: Arc<GameHost>,
  pub(crate) recordings: PathBuf,
  pub(crate) pool: Arc<ThreadPool>,
  pub(crate) stages: StageLog,
}

impl OpeningTree {
  /// Writes the tree named `name` and mounts it as the binary builds a run's host: its configs opened and its material
  /// library read. It holds `configs\system.ltx`, `gamemtl.xr` of no material and the collision form of the fixtures'
  /// floor under `levels\floor`, and no AI map.
  pub(crate) fn write(name: &str) -> Self {
    Self::write_with(
      name,
      OpeningFiles {
        has_collision: true,
        has_level: false,
      },
    )
  }

  /// Writes the tree named `name` as [`Self::write`] does, but for the level's collision form, which it lacks.
  pub(crate) fn write_without_collision(name: &str) -> Self {
    Self::write_with(
      name,
      OpeningFiles {
        has_collision: false,
        has_level: false,
      },
    )
  }

  /// Writes the tree named `name` as [`Self::write`] does, with the level's drawn files besides (`level` and
  /// `level.geom`), so `GameLevel::open` opens it.
  pub(crate) fn write_with_level(name: &str) -> Self {
    Self::write_with(
      name,
      OpeningFiles {
        has_collision: true,
        has_level: true,
      },
    )
  }

  /// Writes and mounts the tree named `name`, holding the level files `files` chooses.
  fn write_with(name: &str, files: OpeningFiles) -> Self {
    let OpeningFiles {
      has_collision,
      has_level,
    } = files;
    let floor: LevelCformGeometry = floor_geometry();
    let mut materials: ChunkWriter = ChunkWriter::new();
    let mut collision: ChunkWriter = ChunkWriter::new();

    GameMtlFile::new(Vec::new(), Vec::new())
      .write(&mut materials)
      .expect("the material library writes");
    LevelCformFile {
      header: LevelCformHeader::of(&floor).expect("the floor's header"),
    }
    .write_with_geometry(&floor, &mut collision)
    .expect("the floor's collision form writes");

    let collision_path: String = format!("levels/{LEVEL_NAME}/{}", LevelCformFile::FILE_NAME);
    let level_path: String = format!("levels/{LEVEL_NAME}/level");
    let geometry_path: String = format!("levels/{LEVEL_NAME}/level.geom");
    let mut files: Vec<(&str, Vec<u8>)> = vec![
      ("configs/system.ltx", SYSTEM.as_bytes().to_vec()),
      (GameMtlFile::FILE_NAME, materials.into_bytes()),
    ];

    if has_collision {
      files.push((&collision_path, collision.into_bytes()));
    }

    if has_level {
      files.push((&level_path, level_bytes()));
      files.push((&geometry_path, geometry_bytes()));
    }

    let root: PathBuf = GeneratedTree::fill(&format!("game/opening-{name}/tree"), &files).expect("the tree is written");
    let tree: GameFileSystem = GameFileSystem::mount(&root).expect("the tree mounts");
    let configs: GameConfigs = tree.open_configs().expect("the configs open");
    let materials: GameMtlFile = tree.read_materials().expect("the material library reads");

    Self {
      root,
      host: Arc::new(GameHost::new(tree, configs, materials)),
      recordings: GeneratedResources::path(&format!("game/opening-{name}/recordings")),
      pool: Arc::new(create_test_pool(1)),
      stages: StageLog::default(),
    }
  }

  /// Returns where the recording `name` of this tree's games goes.
  pub(crate) fn get_recording(&self, name: &str) -> PathBuf {
    self.recordings.join(format!("{name}.jsonl"))
  }

  /// Opens the game `request` asks for from `spawn`, as the binary opens one: the simulation's read, its stages told to
  /// the tree's [`StageLog`], then the session over it with the level starting the camera at [`START`], the fixtures'
  /// skeletons and shells, and the tests' build.
  ///
  /// # Errors
  ///
  /// Returns the read's error, or the session's.
  pub(crate) fn open(&self, request: &GameLoadRequest, spawn: GameSpawnStart) -> XrfResult<GameSession> {
    let read: GameSessionRead = GameSessionRead::read(
      request,
      Arc::clone(&self.host),
      spawn,
      GameSessionReadContext {
        pool: &self.pool,
        observer: &self.stages,
      },
    )?;

    GameSession::open(
      read,
      GameSessionParts {
        camera: MovementCamera::looking_at(START, START + Vec3::Z),
        visuals: fixture_visuals(),
        build: test_build(),
      },
      &self.pool,
    )
  }

  /// Opens the game `request` asks for from `spawn` through the simulation's one opening, as the binary opens one: the
  /// level read beside the simulation's read, every stage told to the tree's [`StageLog`], by the tests' build.
  ///
  /// # Errors
  ///
  /// Returns the opening's error.
  pub(crate) fn open_with_level(
    &self,
    request: &GameLoadRequest,
    spawn: GameSpawnStart,
  ) -> XrfResult<GameLevelSession> {
    GameSessionOpening {
      request,
      host: Arc::clone(&self.host),
      spawn,
      build: test_build(),
    }
    .open(GameSessionReadContext {
      pool: &self.pool,
      observer: &self.stages,
    })
  }
}

/// The level files an [`OpeningTree`] holds besides its configs and materials.
struct OpeningFiles {
  /// Whether it holds the level's collision form, which the physics reads.
  has_collision: bool,
  /// Whether it holds the level's drawn files, which `GameLevel::open` reads.
  has_level: bool,
}

/// A stage of the read begun or finished, as an observer is told it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum StageEvent {
  Began(GameSessionReadStage),
  Finished(GameSessionReadStage),
}

/// Observer of a read keeping what it was told, in the order told.
#[derive(Default)]
pub(crate) struct StageLog {
  events: Mutex<Vec<StageEvent>>,
}

impl StageLog {
  /// Lists what the observer was told of `stage`, in order, apart from the other stages, which read beside it.
  pub(crate) fn list(&self, stage: GameSessionReadStage) -> Vec<StageEvent> {
    self
      .events
      .lock()
      .expect("the log")
      .iter()
      .copied()
      .filter(|event| matches!(event, StageEvent::Began(told) | StageEvent::Finished(told) if *told == stage))
      .collect()
  }
}

impl GameSessionReadObserver for StageLog {
  fn begin(&self, stage: GameSessionReadStage) {
    self.events.lock().expect("the log").push(StageEvent::Began(stage));
  }

  fn finish(&self, stage: GameSessionReadStage) {
    self.events.lock().expect("the log").push(StageEvent::Finished(stage));
  }
}

/// Builds the start of spawn [`SPAWN`] of `guid` in memory, in the shape `GameSpawnStart::of_spawn` gives a spawn file:
/// the fixtures' graph with the tree's level, and the actor alone at [`START`] on it, on the graph's vertex there. It
/// places no spawn object, so the start finds no ladder, custom data or smart terrain in it.
pub(crate) fn spawn_start(guid: Uuid) -> GameSpawnStart {
  let graph: GameGraph = graph_named(LEVEL_NAME, NEXT_LEVEL_NAME);
  let level: GameGraphLevel = graph
    .get_levels()
    .iter()
    .find(|level| level.id == LEVEL)
    .cloned()
    .expect("the graph's level");
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let player: ObjectId = objects
    .create(
      ObjectRecord {
        section: String::from("actor"),
        ..record(String::from("actor"), ClsId::SActor, START, 0)
      },
      Some(LEVEL),
    )
    .expect("the actor's record");

  GameSpawnStart {
    name: String::from(SPAWN),
    spawn: GameSpawn {
      guid,
      placed: SpawnPlacedObjects {
        levels: Vec::new(),
        objects: Vec::new(),
        total: 0,
        skipped: Vec::new(),
      },
      graph,
      patrols: GamePatrols::default(),
    },
    objects,
    player,
    level,
  }
}

/// Creates the request for a new game of [`SPAWN`] from `tree`, on foot, recording or replaying as `recording` says,
/// or live and unrecorded without one.
pub(crate) fn request(tree: &OpeningTree, recording: Option<GameRecordingRequest>) -> GameLoadRequest {
  GameLoadRequest {
    tree: tree.root.clone(),
    spawn: String::from(SPAWN),
    game: GameLoadSource::New {
      seed: SEED,
      rules: GameRules::default(),
    },
    mode: MovementMode::Walk,
    recording,
    is_paused: false,
  }
}

/// Creates the request to replay `file`, neither recorded again, fast-forwarded nor saved along the way.
pub(crate) fn replay(file: &Path) -> GameRecordingRequest {
  GameRecordingRequest::Replay {
    file: file.to_path_buf(),
    record: None,
    is_fast_forward: false,
    is_exit_at_end: false,
    save_every: None,
  }
}

/// Returns the digest of `session`'s state at the tick it opened on.
pub(crate) fn digest(session: &GameSession) -> String {
  GameStateDigest::of(session.tick, &session.state).to_string()
}

/// The smallest `level` a read takes: a header, a shader table of one entry and an empty run of visuals.
pub(crate) fn level_bytes() -> Vec<u8> {
  let mut bytes: Vec<u8> = Vec::new();
  let mut shaders: Vec<u8> = 1u32.to_le_bytes().to_vec();

  shaders.extend_from_slice(b"def_shaders\\def_vertex/prop\\prop_fence\0");
  ChunkWriter::write_framed(&mut bytes, LevelHeaderChunk::CHUNK_ID, &[14, 0, 1, 0]).expect("the header is written");
  ChunkWriter::write_framed(&mut bytes, LevelShadersChunk::CHUNK_ID, &shaders).expect("the shaders are written");
  ChunkWriter::write_framed(&mut bytes, LevelVisualsChunk::CHUNK_ID, &[]).expect("the visuals are written");

  bytes
}

/// The smallest `level.geom`: no vertex buffers and no index buffers.
pub(crate) fn geometry_bytes() -> Vec<u8> {
  let mut bytes: Vec<u8> = Vec::new();

  ChunkWriter::write_framed(&mut bytes, LevelGeomFile::VERTEX_BUFFERS_CHUNK_ID, &0u32.to_le_bytes())
    .expect("the vertex buffers are written");
  ChunkWriter::write_framed(&mut bytes, LevelGeomFile::INDEX_BUFFERS_CHUNK_ID, &0u32.to_le_bytes())
    .expect("the index buffers are written");

  bytes
}

/// Returns the walk commands at `tick` for `player`: forward from the start, a turn every second by an angle without a
/// short decimal, then a held walk, a sprint, a jump, a flight and a landing.
pub(crate) fn walk_at(player: ObjectId, tick: u64) -> Vec<GameCommand> {
  let control = |control: GameControl| {
    GameCommand::Control(GameControlCommand {
      creature: player.get_raw(),
      control,
    })
  };
  let press = |action: MovementAction, is_pressed: bool| {
    control(GameControl::Input(MovementInput {
      at: Duration::ZERO,
      kind: MovementInputKind::Action { action, is_pressed },
    }))
  };
  let noclip = || GameCommand::World(GameWorldCommand::Noclip);
  let mut commands: Vec<GameCommand> = match tick {
    0 => vec![press(MovementAction::Forward, true)],
    250 => vec![press(MovementAction::Accel, true), press(MovementAction::Right, true)],
    400 => vec![press(MovementAction::Accel, false), press(MovementAction::Right, false)],
    500 => vec![press(MovementAction::Sprint, true)],
    510 => vec![press(MovementAction::Sprint, false)],
    700 => vec![press(MovementAction::Up, true)],
    705 => vec![press(MovementAction::Up, false)],
    900 => vec![noclip(), press(MovementAction::Up, true)],
    1_000 => vec![press(MovementAction::Up, false), noclip()],
    1_300 => vec![press(MovementAction::Down, true)],
    _ => Vec::new(),
  };

  if tick % 100 == 50 {
    commands.push(control(GameControl::Face(MovementHeading {
      yaw: (tick as f32).sqrt() / 7.0,
      pitch: -1.0 / 3.0,
    })));
  }

  commands
}

/// Returns the walk commands at `tick` for the fixtures' player.
pub(crate) fn commands_at(tick: u64) -> Vec<GameCommand> {
  walk_at(player_id(), tick)
}

/// Returns the fields block a pin keeps of `digests`: a line a field, its path and value in eight hexadecimal digits, in
/// the order the state writes them.
pub(crate) fn format_fields(digests: &GameStateDigests) -> String {
  digests
    .list_fields()
    .iter()
    .map(|path| format!("{path} {:08x}\n", digests.get_value(path).unwrap_or(0)))
    .collect()
}

/// Checks `digests` against the pin `name`: its root digest `root`, the authority recordings follow, and its fields
/// block `fields` ([`format_fields`]), which tells a moved root where it moved. Either failing, the failure lists the
/// fields moved and prints the block to paste.
pub(crate) fn assert_pinned(digests: &GameStateDigests, name: &str, root: &str, fields: &str) {
  let block: String = format_fields(digests);
  let pinned: Vec<(&str, &str)> = fields.lines().filter_map(|line| line.trim().split_once(' ')).collect();
  let current: Vec<(&str, &str)> = block.lines().filter_map(|line| line.split_once(' ')).collect();
  let moved: Vec<&str> = current
    .iter()
    .filter(|field| !pinned.contains(field))
    .map(|(path, _)| *path)
    .chain(
      pinned
        .iter()
        .filter(|(path, _)| !current.iter().any(|(current, _)| current == path))
        .map(|(path, _)| *path),
    )
    .collect();
  let whole: String = digests.whole.to_string();

  assert!(
    whole == root,
    "the state's digest {whole} is not `{name}`'s {root}, so recordings made before no longer match: record again the \
     replays kept to check the game against, then set the new digest in `{name}` and this block in `{name}_FIELDS`; \
     the fields moved: {}\n{block}",
    moved.join(", ")
  );
  assert!(
    moved.is_empty(),
    "the state's digest holds as `{name}`, but its fields moved: {}; set this block in `{name}_FIELDS`\n{block}",
    moved.join(", ")
  );
}
