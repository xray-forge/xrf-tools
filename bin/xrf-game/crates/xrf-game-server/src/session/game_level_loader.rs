use std::sync::Arc;
use std::time::Instant;

use xrf_cache::{DerivedDataCache, DerivedDataKey};
use xrf_error::{XrfError, XrfResult};
use xrf_game_archive::StateHasher;
use xrf_game_collision::Obstacles;
use xrf_game_graph::{GameGraph, GameGraphLevel};
use xrf_game_navigation::{Crowd, NavigationGrid};
use xrf_game_state::{GameLadders, GameLevelMap, GameLevelState};
use xrf_gamemtl::GameMtlFile;
use xrf_level::{LevelAiFile, LevelAiNodes};
use xrf_level_source::{LevelCollisionForm, LevelCollisionFormPart, SelectedLevel};
use xrf_physics::{PhysicsLevel, PhysicsWorld};
use xrf_session::{SessionPartId, SessionSnapshot};

use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::level::game_level::GameLevel;

/// Reads the simulated part of a level by name, beside the loop: its physics world and navigation grid, on the game
/// graph level of that name, with its ladders from the spawn. A game's start reads its first level's parts under its
/// own load stages; a level change, live or replayed, reads every later one here. Cheap to clone, so a travel thread
/// takes its own.
#[derive(Clone)]
pub(crate) struct GameLevelLoader {
  host: Arc<GameHost>,
  graph: Arc<GameGraph>,
  ladders: Arc<GameLadders>,
}

impl GameLevelLoader {
  /// The cache levels' built collision is kept in: the physics world's shapes, and the drawn level's tracer.
  pub(crate) const COLLISION_STORE: &'static str = "level-collision";

  /// The bucket a level's physics world is kept in, by the fingerprint of its form and materials.
  const PHYSICS_BUCKET: &'static str = "physics";

  /// What the physics read of a level names among its parts: the collision form, which it shares with the level's other
  /// readers of it.
  const PHYSICS_DEPENDENCIES: &'static [SessionPartId] = &[SessionPartId::of::<LevelCollisionFormPart>()];

  pub(crate) fn new(host: Arc<GameHost>, graph: Arc<GameGraph>, ladders: Arc<GameLadders>) -> Self {
    Self { host, graph, ladders }
  }

  pub(crate) fn get_host(&self) -> &Arc<GameHost> {
    &self.host
  }

  pub(crate) fn get_graph(&self) -> &GameGraph {
    &self.graph
  }

  /// Finds the game graph level `name`, ignoring case, as the console names it.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming the graph's levels when it has none of that name.
  pub(crate) fn find_level(&self, name: &str) -> XrfResult<&GameGraphLevel> {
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

  /// The simulated part of graph level `level`: its physics world and navigation grid, as read.
  pub(crate) fn create_state(
    &self,
    level: &GameGraphLevel,
    physics: PhysicsWorld,
    map: GameLevelMap,
  ) -> GameLevelState {
    GameLevelState {
      name: level.name.clone(),
      physics,
      obstacles: Obstacles::default(),
      graph_level: Some(level.id),
      navigation_grid: map.grid,
      crowd: Crowd::default(),
      identity: map.identity,
      ladders: self.ladders.get(Some(level.id)),
      entered: 0,
    }
  }

  /// Reads the physics world of `level`, opened as `level_name` from `host`'s tree, over the level's collision form,
  /// which its other readers share.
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

  /// The physics world of `level_name`'s collision `form`, with a mesh per game material of `host`. A level built
  /// before from the same form and materials is restored from the host's collision cache in milliseconds; any other is
  /// built across the pool, a large level in under half a second on 12 cores, then kept there for the next load.
  ///
  /// # Errors
  ///
  /// Returns an error when the level's collision does not build.
  pub(crate) fn build_world(host: &GameHost, form: &LevelCollisionForm, level_name: &str) -> XrfResult<PhysicsWorld> {
    let started: Instant = Instant::now();
    let level: PhysicsLevel = match host.get_derived_data() {
      Some(cache) => Self::read_cached_level(cache.as_ref(), form, host.get_materials(), level_name)?,
      None => {
        log::info!("Physics: '{level_name}' is built, as this run keeps no collision cache");

        Self::build_level(form, host.get_materials(), level_name)?
      }
    };
    let world: PhysicsWorld = PhysicsWorld::with_level(&level)?;

    log::info!(
      "Physics: '{level_name}' ready in {:.1?}, {} passable faces left out, {} too thin dropped",
      started.elapsed(),
      level.get_passable(),
      level.get_dropped()
    );

    Ok(world)
  }

  /// The level built from `form` with `materials`, restored from `cache` on a hit, else built and written there. A miss
  /// is told as news; a cached level that does not restore, being of another build of the engine or damaged, is
  /// warned of, then built and replaced.
  #[expect(unsafe_code, reason = "a cached level is restored through the engine's unsafe call")]
  fn read_cached_level(
    cache: &dyn DerivedDataCache,
    form: &LevelCollisionForm,
    materials: &GameMtlFile,
    level_name: &str,
  ) -> XrfResult<PhysicsLevel> {
    let fingerprint: [u8; 16] = PhysicsLevel::fingerprint(&form.key, materials);
    let key: DerivedDataKey = DerivedDataKey::new(Self::PHYSICS_BUCKET, fingerprint);

    match cache.get(key) {
      // SAFETY: the cache reads only the game's own cache directory, which holds what this function wrote; the header's
      // checksum and build id refuse bytes damaged or saved by another engine build, and a file crafted there needs
      // the right to change the game's own files already.
      Some(bytes) => match unsafe { PhysicsLevel::restore_state(&bytes, &fingerprint) } {
        Ok(level) => return Ok(level),
        Err(error) => {
          log::warn!("Physics: '{level_name}' is built again, as its cached collision is rejected: {error}");
        }
      },
      None => log::info!("Physics: '{level_name}' is built, as no collision is cached for its form and materials"),
    }

    let level: PhysicsLevel = Self::build_level(form, materials, level_name)?;

    match level.save_state(&fingerprint) {
      Ok(bytes) => cache.put(key, &bytes),
      Err(error) => {
        log::warn!("Physics: '{level_name}''s collision was not cached, so the next load builds it again: {error}");
      }
    }

    Ok(level)
  }

  /// The level `form` holds, built with `materials`.
  fn build_level(form: &LevelCollisionForm, materials: &GameMtlFile, level_name: &str) -> XrfResult<PhysicsLevel> {
    let started: Instant = Instant::now();
    let level: PhysicsLevel = PhysicsLevel::of_cform(&form.geometry, materials)?;

    log::info!(
      "Physics: '{level_name}' built from {} faces in {:.1?}",
      form.geometry.get_faces().len(),
      started.elapsed()
    );

    Ok(level)
  }

  /// Reads the AI map of `level_name` (`levels\<name>\level.ai`): its navigation grid, as the level viewer reads it
  /// for drawing, and the level's identity, the hash of the map's bytes; no grid and identity 0 for a level without
  /// one.
  ///
  /// # Errors
  ///
  /// Returns an error when the map is present but unreadable.
  pub(crate) fn read_map(tree: &GameFileSystem, level_name: &str) -> XrfResult<GameLevelMap> {
    let started: Instant = Instant::now();
    let Some(bytes) = tree.read_ai_map(level_name)? else {
      log::info!("Navigation grid: '{level_name}' has no AI map, so its creatures stand");

      return Ok(GameLevelMap {
        grid: None,
        identity: 0,
      });
    };
    let identity: u64 = {
      let mut hasher: StateHasher = StateHasher::default();

      hasher.write_bytes(&bytes);
      hasher.get_hash()
    };
    let unread = |error: XrfError| {
      GameFileSystem::create_level_source(level_name).create_read_error(LevelAiFile::FILE_NAME, &error)
    };
    let (file, nodes): (LevelAiFile, LevelAiNodes) = LevelAiFile::read_with_nodes_from_bytes(bytes).map_err(unread)?;
    let grid: NavigationGrid = NavigationGrid::new(file.header, nodes).map_err(unread)?;

    log::info!(
      "Navigation grid: '{level_name}' has {} AI map nodes in {} regions, {:.1} MB kept, read in {:.1?}",
      grid.get_node_count(),
      grid.get_region_count(),
      grid.get_size() as f64 / 1_048_576.0,
      started.elapsed()
    );

    Ok(GameLevelMap {
      grid: Some(grid),
      identity,
    })
  }
}
