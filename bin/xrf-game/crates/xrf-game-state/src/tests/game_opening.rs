//! A game opened from a tree the test writes, with no window, as the binary opens one: the recording opened, the
//! spawn's start, the level's physics and AI map read, then the session over them. The spawn's start is built in
//! memory, so no spawn file is read.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use uuid::{Uuid, uuid};
use xrf_chunk::ChunkWriter;
use xrf_error::XrfResult;
use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_collision::fixtures::fixture_shells::FixtureShells;
use xrf_game_graph::{GameGraph, GameGraphLevel, GamePatrols};
use xrf_game_movement::{MovementCamera, MovementMode};
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry};
use xrf_gamemtl::GameMtlFile;
use xrf_job::parallel::ThreadPool;
use xrf_job::testing::create_test_pool;
use xrf_level::{LevelCformFile, LevelCformGeometry, LevelCformHeader};
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;
use xrf_spawn::{ClsId, SpawnPlacedObjects};
use xrf_testing::{GeneratedResources, GeneratedTree};

use crate::fixtures::fixture_states::{LEVEL, floor_geometry, graph_named, record, test_build};
use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::record::game_recording_header::GameRecordingHeader;
use crate::record::game_replay::GameReplay;
use crate::record::game_state_digest::GameStateDigest;
use crate::session::game_level_loader::GameLevelLoader;
use crate::session::game_level_map::GameLevelMap;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::game_session::GameSession;
use crate::session::game_session_parts::GameSessionParts;
use crate::session::game_session_recording::GameSessionRecording;
use crate::spawn::game_spawn::GameSpawn;
use crate::spawn::game_spawn_start::GameSpawnStart;
use crate::spawn::game_start::GameStart;
use crate::state::game_state::GameState;

/// Digest of the game the opening below opens, at its tick 0. A change to what a new game reads from its tree and spawn,
/// to how the opening builds the state from it, or to digested data moves it, and recordings made before part from
/// this build at their first digest: record again the replays kept to check the game against, then set the new digest
/// here.
const OPENED: &str = "96c0e41042b01d68";

/// `system.ltx` of the tree: empty. The configs open only where it resolves, and a new game reads each section and file
/// it lacks as Call of Pripyat's or xrf-engine's defaults, each an issue logged.
const SYSTEM: &str = "";

/// Name the tree's one level has in the game graph, and of its directory under `levels`.
const LEVEL_NAME: &str = "floor";

/// Name the graph gives the level its one edge leads to, which the tree holds no files for.
const NEXT_LEVEL_NAME: &str = "beyond";

/// Spawn name the requests ask for and the recordings name.
const SPAWN: &str = "test";

/// GUID of the spawn the games open from.
const SPAWN_GUID: Uuid = uuid!("5b0c1c2e-4f63-4c1a-9d2b-7e3f7a1d0c41");

/// GUID of another spawn, a recording of which no game of [`SPAWN_GUID`] replays.
const OTHER_SPAWN_GUID: Uuid = uuid!("c7d2a9e0-31b4-4e8f-a6c5-0b9d8e7f6a52");

/// Seed of every game the tests open.
const SEED: u64 = 7;

/// Where the spawn places the actor on the floor, off the graph's vertex at the origin, and where the level starts the
/// camera.
const START: Vec3 = Vec3::new(3.0, 0.0, 4.0);

/// A tree the test wrote, mounted as a run's host, with the pool a game opens on and where its recordings go.
struct OpeningTree {
  root: PathBuf,
  host: Arc<GameHost>,
  recordings: PathBuf,
  pool: Arc<ThreadPool>,
}

impl OpeningTree {
  /// Writes the tree named `name` and mounts it as the binary builds a run's host: its configs opened and its material
  /// library read. It holds `configs\system.ltx`, `gamemtl.xr` of no material and the collision form of the fixtures'
  /// floor under `levels\floor`, and no AI map.
  fn write(name: &str) -> Self {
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

    let root: PathBuf = GeneratedTree::fill(
      &format!("game/opening-{name}/tree"),
      &[
        ("configs/system.ltx", SYSTEM.as_bytes().to_vec()),
        (GameMtlFile::FILE_NAME, materials.into_bytes()),
        (
          &format!("levels/{LEVEL_NAME}/{}", LevelCformFile::FILE_NAME),
          collision.into_bytes(),
        ),
      ],
    )
    .expect("the tree is written");
    let tree: GameFileSystem = GameFileSystem::mount(&root).expect("the tree mounts");
    let configs: GameConfigs = tree.open_configs().expect("the configs open");
    let materials: GameMtlFile = tree.read_materials().expect("the material library reads");

    Self {
      root,
      host: Arc::new(GameHost::new(tree, configs, materials)),
      recordings: GeneratedResources::path(&format!("game/opening-{name}/recordings")),
      pool: Arc::new(create_test_pool(1)),
    }
  }

  /// Returns where the recording `name` of this tree's games goes.
  fn get_recording(&self, name: &str) -> PathBuf {
    self.recordings.join(format!("{name}.jsonl"))
  }

  /// Opens the game `request` asks for from `spawn`, as the binary opens one: the recording first, then the new game's
  /// start, the level's physics and its AI map, each error taken in that order, then the session over them with the
  /// level starting the camera at [`START`], the fixtures' skeletons and shells, and the tests' build.
  ///
  /// # Errors
  ///
  /// Returns the first read's error, or the session's.
  fn open(&self, request: &GameLoadRequest, spawn: GameSpawnStart) -> XrfResult<GameSession> {
    let recording: GameSessionRecording = GameSessionRecording::open(request, &spawn)?;
    let level_name: String = spawn.level.name.clone();
    let tree: &GameFileSystem = self.host.get_file_system();
    let start: XrfResult<GameStart> = GameStart::read(tree, self.host.get_configs(), spawn, request.game.get_seed());
    let physics: XrfResult<PhysicsWorld> = GameLevelLoader::read_physics(tree, &level_name, self.host.get_materials());
    let map: XrfResult<GameLevelMap> = GameLevelLoader::read_map(tree, &level_name);

    GameSession::open(
      request,
      GameSessionParts {
        host: Arc::clone(&self.host),
        start: start?,
        camera: MovementCamera::looking_at(START, START + Vec3::Z),
        skeletons: Arc::new(FixtureSkeletons::of_fixture()),
        shells: Arc::new(FixtureShells::of_fixture()),
        physics: physics?,
        map: map?,
        build: test_build(),
        recording,
      },
      &self.pool,
    )
  }
}

/// Builds the start of spawn [`SPAWN`] of `guid` in memory, in the shape `GameSpawnStart::read` gives a spawn file:
/// the fixtures' graph with the tree's level, and the actor alone at [`START`] on it, on the graph's vertex there. It
/// places no spawn object, so the start finds no ladder, custom data or smart terrain in it.
fn spawn_start(guid: Uuid) -> GameSpawnStart {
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
fn request(tree: &OpeningTree, recording: Option<GameRecordingRequest>) -> GameLoadRequest {
  GameLoadRequest {
    tree: tree.root.clone(),
    spawn: String::from(SPAWN),
    game: GameLoadSource::New { seed: SEED },
    mode: MovementMode::Walk,
    recording,
    is_paused: false,
  }
}

/// Creates the request to replay `file`, neither recorded again, fast-forwarded nor saved along the way.
fn replay(file: &Path) -> GameRecordingRequest {
  GameRecordingRequest::Replay {
    file: file.to_path_buf(),
    record: None,
    is_fast_forward: false,
    is_exit_at_end: false,
    save_every: None,
  }
}

/// Returns the digest of `session`'s state at the tick it opened on.
fn digest(session: &GameSession) -> String {
  GameStateDigest::of(session.tick, &session.state).to_string()
}

#[test]
fn opens_a_game_from_a_tree_recording_to_a_file_at_the_pinned_digest() {
  let tree: OpeningTree = OpeningTree::write("recorded");
  let file: PathBuf = tree.get_recording("session");
  let request: GameLoadRequest = request(&tree, Some(GameRecordingRequest::Record(file.clone())));
  let session: GameSession = tree.open(&request, spawn_start(SPAWN_GUID)).expect("the game opens");

  assert_eq!(session.tick, 0);
  assert_eq!(session.recording, request.recording);
  assert!(session.loop_session.observer.is_some(), "the recorder watches the loop");
  assert!(session.loop_session.replay.is_none() && session.replay_verdict.is_none());
  // The file is written as the game opens, its header naming the spawn and seed it opened from.
  assert_eq!(
    GameReplay::read_header(&file).expect("the recording's header reads"),
    GameRecordingHeader::of(&request, SEED, SPAWN_GUID)
  );
  assert_eq!(
    digest(&session),
    OPENED,
    "the opened game's digest changed, so recordings made before no longer match: record again the replays kept to \
     check the game against, then set the new digest in `OPENED`"
  );
}

#[test]
fn opens_a_replay_of_its_recording_at_the_same_digest() {
  let tree: OpeningTree = OpeningTree::write("replayed");
  let file: PathBuf = tree.get_recording("session");
  let recorded: String = {
    let session: GameSession = tree
      .open(
        &request(&tree, Some(GameRecordingRequest::Record(file.clone()))),
        spawn_start(SPAWN_GUID),
      )
      .expect("the game opens");

    digest(&session)
  };
  let session: GameSession = tree
    .open(&request(&tree, Some(replay(&file))), spawn_start(SPAWN_GUID))
    .expect("the replay opens");

  assert!(session.loop_session.replay.is_some() && session.replay_verdict.is_some());
  assert_eq!(digest(&session), recorded);
  assert_eq!(digest(&session), OPENED);
}

#[test]
fn refuses_a_replay_of_a_recording_made_from_another_spawn_saying_why() {
  let tree: OpeningTree = OpeningTree::write("other-spawn");
  let file: PathBuf = tree.get_recording("other");

  drop(
    tree
      .open(
        &request(&tree, Some(GameRecordingRequest::Record(file.clone()))),
        spawn_start(OTHER_SPAWN_GUID),
      )
      .expect("the other spawn's game opens"),
  );

  let refusal: String = tree
    .open(&request(&tree, Some(replay(&file))), spawn_start(SPAWN_GUID))
    .err()
    .map(|error| error.to_string())
    .unwrap_or_default();

  assert!(
    refusal.contains(&format!(
      "the recording was made from spawn '{SPAWN}' of GUID {OTHER_SPAWN_GUID}, and this tree's is {SPAWN_GUID}"
    )),
    "{refusal}"
  );
}

/// A live game, which no recording watches, opens the actor's level without an AI map with no grid and identity 0, the
/// actor standing where the level starts the camera, on the spawn's graph level and the graph's vertex there, on no AI
/// map node; and it is the game a recorded opening opens.
#[test]
fn opens_the_actors_level_without_an_ai_map_with_the_player_standing_at_the_start() {
  let tree: OpeningTree = OpeningTree::write("level");
  let session: GameSession = tree
    .open(&request(&tree, None), spawn_start(SPAWN_GUID))
    .expect("the game opens");
  let state: &GameState = &session.state;

  assert!(session.recording.is_none());
  assert!(session.loop_session.observer.is_none() && session.loop_session.replay.is_none());
  assert_eq!(session.level, LEVEL_NAME);
  assert_eq!(state.level.name, LEVEL_NAME);
  assert_eq!(state.level.graph_level, Some(LEVEL));
  assert!(state.level.navigation_grid.is_none());
  assert_eq!(state.level.identity, 0);
  assert_eq!(state.level.entered, 0);
  assert_eq!(
    state.world.objects.get_place(state.world.player),
    Some(ObjectPlace {
      position: START,
      direction: Vec3::Z,
      level: Some(LEVEL),
      game_vertex: Some(0),
      level_vertex: None,
    })
  );
  assert_eq!(state.world.random.get_seed(), SEED);
  assert_eq!(digest(&session), OPENED, "a recording never steers the game it records");
}
