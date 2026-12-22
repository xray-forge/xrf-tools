//! Helpers the session's tests share: a tree a test writes, mounted as a run's host, the requests that open games from
//! it, and the smallest level files a level's read takes.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use uuid::{Uuid, uuid};
use xrf_chunk::ChunkWriter;
use xrf_error::XrfResult;
use xrf_game_movement::{MovementCamera, MovementMode};
use xrf_game_state::fixtures::fixture_starts::{LEVEL_NAME, SEED, SPAWN, START, SYSTEM};
use xrf_game_state::fixtures::fixture_states::{fixture_visuals, floor_geometry};
use xrf_game_state::{GameRules, GameSpawnStart, GameStateDigest};
use xrf_gamemtl::GameMtlFile;
use xrf_job::parallel::ThreadPool;
use xrf_job::testing::create_test_pool;
use xrf_level::{
  LevelCformFile, LevelCformGeometry, LevelCformHeader, LevelGeomFile, LevelHeaderChunk, LevelShadersChunk,
  LevelVisualsChunk,
};
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;
use xrf_testing::{GeneratedResources, GeneratedTree};

use crate::fixtures::fixture_saves::test_build;
use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::level::game_level::GameLevel;
use crate::session::game_level_loader::GameLevelLoader;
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

/// GUID of another spawn, a recording of which no game of the fixtures' spawn replays.
pub(crate) const OTHER_SPAWN_GUID: Uuid = uuid!("c7d2a9e0-31b4-4e8f-a6c5-0b9d8e7f6a52");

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
  /// library read. It holds `configs\system.ltx`, `gamemtl.xr` of no material, and under `levels\floor` the level's
  /// drawn files (`level` and `level.geom`), so `GameLevel::open` opens it, and the collision form of the fixtures'
  /// floor; no AI map.
  pub(crate) fn write(name: &str) -> Self {
    Self::write_with(
      name,
      OpeningFiles {
        has_collision: true,
        has_level: true,
      },
    )
  }

  /// Writes the tree named `name` as [`Self::write`] does, but for the level's collision form, which it lacks.
  pub(crate) fn write_without_collision(name: &str) -> Self {
    Self::write_with(
      name,
      OpeningFiles {
        has_collision: false,
        has_level: true,
      },
    )
  }

  /// Writes the tree named `name` as [`Self::write`] does, but for the level's drawn files, which it lacks.
  pub(crate) fn write_without_level(name: &str) -> Self {
    Self::write_with(
      name,
      OpeningFiles {
        has_collision: true,
        has_level: false,
      },
    )
  }

  /// Writes and mounts the tree named `name`, holding the level files `files` chooses.
  fn write_with(name: &str, files: OpeningFiles) -> Self {
    let OpeningFiles {
      has_collision,
      has_level,
    } = files;
    let mut materials: ChunkWriter = ChunkWriter::new();

    GameMtlFile::new(Vec::new(), Vec::new())
      .write(&mut materials)
      .expect("the material library writes");

    let collision_path: String = format!("levels/{LEVEL_NAME}/{}", LevelCformFile::FILE_NAME);
    let level_path: String = format!("levels/{LEVEL_NAME}/level");
    let geometry_path: String = format!("levels/{LEVEL_NAME}/level.geom");
    let mut files: Vec<(&str, Vec<u8>)> = vec![
      ("configs/system.ltx", SYSTEM.as_bytes().to_vec()),
      (GameMtlFile::FILE_NAME, materials.into_bytes()),
    ];

    if has_collision {
      files.push((&collision_path, collision_bytes()));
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

  /// Opens the game `request` asks for from `spawn`: the simulation's read, then the level and its physics, each stage
  /// told to the tree's [`StageLog`], then the session over them with the camera starting at [`START`], the fixtures'
  /// skeletons and shells, and the tests' build.
  ///
  /// # Errors
  ///
  /// Returns the read's error, the level's, the physics' or the session's.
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
    let level: GameLevel =
      GameSessionReadStage::Level.run(&self.stages, || GameLevel::open(&self.host, LEVEL_NAME, &self.pool))?;
    let physics: PhysicsWorld = GameSessionReadStage::Physics.run(&self.stages, || {
      GameLevelLoader::read_physics(&self.host, &level, LEVEL_NAME)
    })?;

    GameSession::open(
      read,
      GameSessionParts {
        camera: MovementCamera::looking_at(START, START + Vec3::Z),
        visuals: fixture_visuals(),
        physics,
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

/// The collision form of the fixtures' floor.
pub(crate) fn collision_bytes() -> Vec<u8> {
  let floor: LevelCformGeometry = floor_geometry();
  let mut collision: ChunkWriter = ChunkWriter::new();

  LevelCformFile {
    header: LevelCformHeader::of(&floor).expect("the floor's header"),
  }
  .write_with_geometry(&floor, &mut collision)
  .expect("the floor's collision form writes");

  collision.into_bytes()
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

/// Returns the files of both levels of the test graph, each the fixtures' floor with nothing drawn.
pub(crate) fn level_files() -> [(&'static str, Vec<u8>); 6] {
  [
    ("levels/shore/level", level_bytes()),
    ("levels/shore/level.geom", geometry_bytes()),
    ("levels/shore/level.cform", collision_bytes()),
    ("levels/hilltop/level", level_bytes()),
    ("levels/hilltop/level.geom", geometry_bytes()),
    ("levels/hilltop/level.cform", collision_bytes()),
  ]
}
