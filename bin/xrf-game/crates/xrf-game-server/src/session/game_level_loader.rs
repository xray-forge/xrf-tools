use std::sync::Arc;
use std::time::Instant;

use xray_level::LevelAiFile;
use xrf_cache::DerivedData;
use xrf_error::{XrfError, XrfResult};
use xrf_game_collision::Obstacles;
use xrf_game_graph::{GraphLevel, WorldGraph};
use xrf_game_navigation::Crowd;
use xrf_game_serialization::StateHasher;
use xrf_game_state::{GameLadders, GameLevelMap, GameLevelState, LevelContents};
use xrf_game_volumes::{SpawnVolumes, VolumeIndex};
use xrf_level_source::{LevelCollisionForm, LevelCollisionFormPart, SelectedLevel};
use xrf_navigation_mesh::NavigationMesh;
use xrf_physics::{PhysicsLevel, PhysicsWorld};
use xrf_session::{SessionPartId, SessionSnapshot};

use crate::host::game_definition_files::GameDefinitionFiles;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::level::game_level::GameLevel;
use crate::session::derived_navigation_mesh::DerivedNavigationMesh;
use crate::session::derived_physics::DerivedPhysics;

/// Reader of a level's simulated part: its physics world, navigation mesh, contents, ladders and volumes. Cheap to
/// clone, so each reading thread takes its own.
#[derive(Clone)]
pub(crate) struct GameLevelLoader {
  host: Arc<GameHost>,
  graph: Arc<WorldGraph>,
  ladders: Arc<GameLadders>,
  volumes: Arc<SpawnVolumes>,
}

impl GameLevelLoader {
  /// Name of the cache of what is built from a level's files: the physics world, the drawn level's tracer and the
  /// navigation mesh.
  pub(crate) const LEVEL_STORE: &'static str = "level";

  /// Level parts the physics read depends on.
  const PHYSICS_DEPENDENCIES: &'static [SessionPartId] = &[SessionPartId::of::<LevelCollisionFormPart>()];

  pub(crate) fn new(
    host: Arc<GameHost>,
    graph: Arc<WorldGraph>,
    ladders: Arc<GameLadders>,
    volumes: Arc<SpawnVolumes>,
  ) -> Self {
    Self {
      host,
      graph,
      ladders,
      volumes,
    }
  }

  pub(crate) fn get_host(&self) -> &Arc<GameHost> {
    &self.host
  }

  pub(crate) fn get_graph(&self) -> &WorldGraph {
    &self.graph
  }

  /// Finds the game graph level `name`, ignoring case.
  ///
  /// # Errors
  ///
  /// Returns an error listing the graph's levels when none has that name.
  pub(crate) fn find_level(&self, name: &str) -> XrfResult<&GraphLevel> {
    self.graph.find_level(name).ok_or_else(|| {
      let levels: Vec<&str> = self
        .graph
        .get_levels()
        .iter()
        .map(|level| level.name.as_str())
        .collect();

      XrfError::invalid(format!(
        "the game graph has no level '{name}'; it has {}",
        levels.join(", ")
      ))
    })
  }

  /// Creates the state of graph level `level` from its `physics`, `map` and `contents`.
  pub(crate) fn create_state(
    &self,
    level: &GraphLevel,
    physics: PhysicsWorld,
    map: GameLevelMap,
    contents: LevelContents,
  ) -> GameLevelState {
    GameLevelState {
      name: level.name.clone(),
      physics,
      obstacles: Obstacles::default(),
      graph_level: Some(level.id),
      navigation_mesh: map.mesh,
      crowd: Crowd::default(),
      identity: map.identity,
      contents,
      ladders: self.ladders.get(Some(level.id)),
      volumes: VolumeIndex::new(self.volumes.get(Some(level.id))),
      entered: 0,
    }
  }

  /// Reads the contents of `level` from its own definition files.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read or has a failure.
  pub(crate) fn read_contents(host: &GameHost, level: &GraphLevel) -> XrfResult<LevelContents> {
    let files: GameDefinitionFiles<LevelContents> =
      GameDefinitionFiles::read_level(host.get_file_system(), &level.name)?;

    log::info!(
      "Level '{}' has {} patrols, read in {:.1?}",
      level.name,
      files.definitions.patrols.len(),
      files.elapsed
    );

    files.into_definitions()
  }

  /// Reads the physics world of `level`, opened as `level_name`, from the collision form it shares with other readers.
  ///
  /// # Errors
  ///
  /// Returns an error when the level's collision does not read or build.
  pub(crate) fn read_physics(host: &GameHost, level: &GameLevel, level_name: &str) -> XrfResult<PhysicsWorld> {
    xrf_profiler::scope!("load physics");

    let snapshot: &SessionSnapshot<SelectedLevel> = level.get_snapshot();

    snapshot.parts.read_declared(
      "physics",
      Self::PHYSICS_DEPENDENCIES,
      &host.get_file_system().search()?,
      |search| {
        let form: Arc<LevelCollisionForm> = LevelCollisionFormPart::get(snapshot, search)?;

        Self::build_world(host, &form, level_name)
      },
    )
  }

  /// Builds the physics world of `level_name` from its collision `form`, with a mesh per game material of `host`. A
  /// level cached for the same form and materials is restored instead; any other is built in parallel and cached.
  ///
  /// # Errors
  ///
  /// Returns an error when the level's collision does not build.
  pub(crate) fn build_world(host: &GameHost, form: &LevelCollisionForm, level_name: &str) -> XrfResult<PhysicsWorld> {
    let started: Instant = Instant::now();
    let level: PhysicsLevel =
      DerivedPhysics::new(level_name, form, host.get_materials()).read(host.get_derived_data().map(Arc::as_ref))?;
    let world: PhysicsWorld = PhysicsWorld::with_level(&level)?;

    log::info!(
      "Physics: '{level_name}' ready in {:.1?}, {} passable faces left out, {} too thin dropped",
      started.elapsed(),
      level.get_passable(),
      level.get_dropped()
    );

    Ok(world)
  }

  /// Reads the AI map of `level_name`: the navigation mesh built from it, and the level's identity, the hash of the
  /// map's bytes. A level without a map has no mesh and identity 0.
  ///
  /// # Errors
  ///
  /// Returns an error when the map is present but unreadable, or no mesh builds from it.
  pub(crate) fn read_map(host: &GameHost, level_name: &str) -> XrfResult<GameLevelMap> {
    let Some(bytes) = host.get_file_system().read_ai_map(level_name)? else {
      log::info!("Navigation mesh: '{level_name}' has no AI map, so its creatures stand");

      return Ok(GameLevelMap {
        mesh: None,
        identity: 0,
      });
    };
    let identity: u64 = {
      let mut hasher: StateHasher = StateHasher::default();

      hasher.write_bytes(&bytes);
      hasher.get_hash()
    };
    let mesh: NavigationMesh = Self::read_navigation_mesh(host, level_name, &bytes).map_err(|error| {
      GameFileSystem::create_level_source(level_name).create_read_error(LevelAiFile::FILE_NAME, &error)
    })?;

    Ok(GameLevelMap {
      mesh: Some(Arc::new(mesh)),
      identity,
    })
  }

  /// Reads the navigation mesh of the AI `map` of `level_name`. A mesh cached for the same map is restored instead; any
  /// other is built in parallel and cached.
  fn read_navigation_mesh(host: &GameHost, level_name: &str, map: &[u8]) -> XrfResult<NavigationMesh> {
    let started: Instant = Instant::now();
    let mesh: NavigationMesh =
      DerivedNavigationMesh { level_name, map }.read(host.get_derived_data().map(Arc::as_ref))?;

    log::info!(
      "Navigation mesh: '{level_name}' has {} polygons, {} links and {} islands, {:.1} MB kept, ready in {:.1?}",
      mesh.get_polygon_count(),
      mesh.get_link_count(),
      mesh.get_island_count(),
      mesh.get_size() as f64 / 1_048_576.0,
      started.elapsed()
    );

    Ok(mesh)
  }
}
