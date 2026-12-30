//! Test fixtures of the session: a tree written by the test, load requests on it, and minimal level files.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use xray_chunk::ChunkWriter;
use xray_gamemtl::GameMtlFile;
use xray_level::{
  LevelCformFile, LevelCformGeometry, LevelCformHeader, LevelGeomFile, LevelHeaderChunk, LevelShadersChunk,
  LevelVisualsChunk,
};
use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_game_graph::{GraphVertexId, WorldGraphBuilder};
use xrf_game_movement::MovementMode;
use xrf_game_state::fixtures::definition_fixtures::read_definitions;
use xrf_game_state::fixtures::difficulty_fixtures::DIFFICULTIES;
use xrf_game_state::fixtures::fixture_starts::{LEVEL_NAME, NEXT_LEVEL_NAME, SEED, SYSTEM, world_start};
use xrf_game_state::fixtures::fixture_states::{fixture_visuals, floor_geometry};
use xrf_game_state::{GameRules, GameStateDigest, GameWorldStart, NewGame};
use xrf_job::parallel::ThreadPool;
use xrf_job::testing::create_test_pool;
use xrf_physics::PhysicsWorld;
use xrf_testing::{GeneratedResources, GeneratedTree};

use crate::fixtures::fixture_saves::test_build;
use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::level::game_level::GameLevel;
use crate::session::game_level_loader::GameLevelLoader;
use crate::session::game_level_session::GameLevelSession;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::game_session::GameSession;
use crate::session::game_session_opening::GameSessionOpening;
use crate::session::game_session_parts::GameSessionParts;
use crate::session::game_session_request::GameSessionRequest;
use crate::session::read::game_session_read::GameSessionRead;
use crate::session::read::game_session_read_context::GameSessionReadContext;
use crate::session::read::game_session_read_observer::GameSessionReadObserver;
use crate::session::read::game_session_read_stage::GameSessionReadStage;

/// Tree written by a test and mounted as a run's host, with a thread pool, a directory for recordings and a log of the
/// read stages.
pub(crate) struct OpeningTree {
  pub(crate) root: PathBuf,
  pub(crate) host: Arc<GameHost>,
  pub(crate) recordings: PathBuf,
  pub(crate) pool: Arc<ThreadPool>,
  pub(crate) stages: StageLog,
}

impl OpeningTree {
  /// Writes and mounts the tree `name`. It holds `configs\system.ltx`, a `gamemtl.xr` without materials, and the level
  /// [`LEVEL_NAME`] and [`NEXT_LEVEL_NAME`], each with its `level`, `level.geom` and collision form, but no AI map.
  pub(crate) fn write(name: &str) -> Self {
    Self::write_with(
      name,
      OpeningFiles {
        has_collision: true,
        has_level: true,
      },
    )
  }

  /// Writes the tree `name` as [`Self::write`] does, without the levels' collision forms.
  pub(crate) fn write_without_collision(name: &str) -> Self {
    Self::write_with(
      name,
      OpeningFiles {
        has_collision: false,
        has_level: true,
      },
    )
  }

  /// Writes the tree `name` as [`Self::write`] does, without the levels' drawn files.
  pub(crate) fn write_without_level(name: &str) -> Self {
    Self::write_with(
      name,
      OpeningFiles {
        has_collision: true,
        has_level: false,
      },
    )
  }

  /// Returns the tree with the fixtures' difficulties as its definitions.
  pub(crate) fn with_difficulties(self) -> Self {
    let Self {
      root,
      host,
      recordings,
      pool,
      stages,
    } = self;
    let host: GameHost = Arc::into_inner(host).expect("no game holds the host yet");

    Self {
      root,
      host: Arc::new(host.with_definitions(read_definitions(DIFFICULTIES))),
      recordings,
      pool,
      stages,
    }
  }

  /// Writes and mounts the tree `name` with the level files `files`.
  fn write_with(name: &str, files: OpeningFiles) -> Self {
    let OpeningFiles {
      has_collision,
      has_level,
    } = files;
    let mut materials: ChunkWriter = ChunkWriter::new();

    GameMtlFile::new(Vec::new(), Vec::new())
      .write(&mut materials)
      .expect("the material library writes");

    let mut files: Vec<(String, Vec<u8>)> = vec![
      (String::from("configs/system.ltx"), SYSTEM.as_bytes().to_vec()),
      (String::from(GameMtlFile::FILE_NAME), materials.into_bytes()),
    ];

    for level in [LEVEL_NAME, NEXT_LEVEL_NAME] {
      if has_collision {
        files.push((
          format!("levels/{level}/{}", LevelCformFile::FILE_NAME),
          collision_bytes(),
        ));
      }

      if has_level {
        files.push((format!("levels/{level}/level"), level_bytes()));
        files.push((format!("levels/{level}/level.geom"), geometry_bytes()));
      }
    }

    let files: Vec<(&str, &[u8])> = files
      .iter()
      .map(|(path, bytes)| (path.as_str(), bytes.as_slice()))
      .collect();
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

  /// Returns the path of the recording `name`.
  pub(crate) fn get_recording(&self, name: &str) -> PathBuf {
    self.recordings.join(format!("{name}.jsonl"))
  }

  /// Opens the game of `request` in `world` with the fixtures' skeletons and shells and the tests' build. The stages
  /// go to the tree's [`StageLog`].
  ///
  /// # Errors
  ///
  /// Returns the first error of the session's read, the level, the physics and the session.
  pub(crate) fn open(&self, request: &GameSessionRequest, world: GameWorldStart) -> XrfResult<GameSession> {
    let read: GameSessionRead = GameSessionRead::read(
      request,
      Arc::clone(&self.host),
      world,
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
        visuals: fixture_visuals(),
        physics,
        build: test_build(),
      },
      &self.pool,
    )
  }

  /// Opens the game of `request` in `world` through `GameSessionOpening`, as the binary does, with the tests' build.
  /// The stages go to the tree's [`StageLog`].
  ///
  /// # Errors
  ///
  /// Returns the opening's error.
  pub(crate) fn open_with_level(
    &self,
    request: &GameSessionRequest,
    world: GameWorldStart,
  ) -> XrfResult<GameLevelSession> {
    GameSessionOpening {
      request,
      host: Arc::clone(&self.host),
      world,
      build: test_build(),
    }
    .open(GameSessionReadContext {
      pool: &self.pool,
      observer: &self.stages,
    })
  }
}

/// Level files of an [`OpeningTree`].
struct OpeningFiles {
  /// Whether the tree has the levels' collision forms.
  has_collision: bool,
  /// Whether the tree has the levels' drawn files, which `GameLevel::open` reads.
  has_level: bool,
}

/// Begin or finish of a read stage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum StageEvent {
  Began(GameSessionReadStage),
  Finished(GameSessionReadStage),
}

/// Observer that keeps the stage events in order.
#[derive(Default)]
pub(crate) struct StageLog {
  events: Mutex<Vec<StageEvent>>,
}

impl StageLog {
  /// Lists the events of `stage` in order. Other stages run in parallel, so their order is not fixed.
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

/// Creates the new game with [`SEED`] and `rules`.
pub(crate) fn new_game(rules: GameRules) -> NewGame {
  NewGame {
    seed: SEED,
    rules,
    actor: None,
    loadout: None,
    facts: BTreeMap::new(),
  }
}

/// Creates the start of [`world_start`] in another world, one level larger, whose recordings that one refuses.
pub(crate) fn other_world_start() -> GameWorldStart {
  let mut builder: WorldGraphBuilder = WorldGraphBuilder::default();
  let mut start: GameWorldStart = world_start();

  for level in start.graph.get_levels() {
    builder.add_level(&level.name);
  }

  builder.add_level("elsewhere");

  for index in 0..start.graph.len() as u32 {
    let id: GraphVertexId = GraphVertexId::of_index(index);

    builder.add_vertex(*start.graph.get_vertex(id).expect("a vertex of the graph"));

    for edge in start.graph.get_edges(id) {
      builder.add_edge(id, *edge);
    }
  }

  start.graph = builder.build().expect("the larger graph builds");
  start
}

/// Creates the request for [`new_game`] of the default rules, on foot, with `recording` if given.
pub(crate) fn request(recording: Option<GameRecordingRequest>) -> GameSessionRequest {
  GameSessionRequest {
    game: new_game(GameRules::default()),
    saved: None,
    level: None,
    mode: MovementMode::Walk,
    recording,
    is_paused: false,
  }
}

/// Creates the request to replay `file` at normal speed, without recording it again or saving on the way.
pub(crate) fn replay(file: &Path) -> GameRecordingRequest {
  GameRecordingRequest::Replay {
    file: file.to_path_buf(),
    record: None,
    is_fast_forward: false,
    is_exit_at_end: false,
    save_every: None,
  }
}

/// Returns the digest of `session`'s state at its start tick.
pub(crate) fn digest(session: &GameSession) -> String {
  GameStateDigest::of(session.tick, &session.state).to_string()
}

/// Creates the collision form of the fixtures' floor.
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

/// Creates the smallest readable `level`: a header, a shader table of one entry and no visuals.
pub(crate) fn level_bytes() -> Vec<u8> {
  let mut bytes: Vec<u8> = Vec::new();
  let mut shaders: Vec<u8> = 1u32.to_le_bytes().to_vec();

  shaders.extend_from_slice(b"def_shaders\\def_vertex/prop\\prop_fence\0");
  ChunkWriter::write_framed(&mut bytes, LevelHeaderChunk::CHUNK_ID, &[14, 0, 1, 0]).expect("the header is written");
  ChunkWriter::write_framed(&mut bytes, LevelShadersChunk::CHUNK_ID, &shaders).expect("the shaders are written");
  ChunkWriter::write_framed(&mut bytes, LevelVisualsChunk::CHUNK_ID, &[]).expect("the visuals are written");

  bytes
}

/// Creates the smallest readable `level.geom`, without vertex and index buffers.
pub(crate) fn geometry_bytes() -> Vec<u8> {
  let mut bytes: Vec<u8> = Vec::new();

  ChunkWriter::write_framed(&mut bytes, LevelGeomFile::VERTEX_BUFFERS_CHUNK_ID, &0u32.to_le_bytes())
    .expect("the vertex buffers are written");
  ChunkWriter::write_framed(&mut bytes, LevelGeomFile::INDEX_BUFFERS_CHUNK_ID, &0u32.to_le_bytes())
    .expect("the index buffers are written");

  bytes
}

/// Creates the files of both levels of the test graph, each the fixtures' floor with nothing drawn.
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
