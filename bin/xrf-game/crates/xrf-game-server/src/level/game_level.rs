use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_game_movement::MovementCamera;
use xrf_game_state::GameLevelVisuals;
use xrf_job::parallel::ThreadPool;
use xrf_level_source::{
  LevelEntry, LevelEnvironment, LevelEnvironmentPart, LevelSource, LevelStart, LevelStartPart, OpenedLevel,
  SelectedLevel,
};
use xrf_math::glam::Vec3;
use xrf_session::{SessionDerived, SessionId, SessionSnapshot};
use xrf_vfs::{XrayRevision, XraySearch};
use xrf_visual::convert_vector;

use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::level::game_visual_source::GameVisualSource;

/// Opened game tree level: world data, player start and environment (weather configs and offered cycles), if readable.
pub struct GameLevel {
  snapshot: Arc<SessionSnapshot<SelectedLevel>>,
  start: Option<LevelStart>,
  environment: Option<Arc<LevelEnvironment>>,
}

impl GameLevel {
  /// Camera height above the origin in metres when the level names no start.
  const FALLBACK_HEIGHT: f32 = 2.0;

  /// Lists the names of `tree`'s levels with geometry, in order.
  ///
  /// # Errors
  ///
  /// Returns an error when the levels cannot be listed.
  pub(crate) fn list_levels(tree: &GameFileSystem) -> XrfResult<Vec<String>> {
    let mut names: Vec<String> = LevelEntry::list(&tree.search()?)?
      .into_iter()
      .filter(|entry| entry.has_geometry)
      .map(|entry| entry.name)
      .collect();

    names.sort();

    Ok(names)
  }

  /// Opens level `name` of `host`'s tree, fanning reads out on `pool`, with data derived from its files kept in the
  /// host's collision cache; one opened before that something still holds, as the world a scene of, is shared, its
  /// session with it, unless the tree changed since (`GameLevelRegistry`).
  ///
  /// # Errors
  ///
  /// Returns an error when the level is unknown or its files do not read.
  pub(crate) fn open(host: &GameHost, name: &str, pool: &ThreadPool) -> XrfResult<Self> {
    let tree: &GameFileSystem = host.get_file_system();
    let levels: Vec<String> = Self::list_levels(tree)?;

    if !levels.iter().any(|level| level == name) {
      return Err(XrfError::not_found(format!(
        "the tree has no level '{name}': it has {}",
        levels.join(", ")
      )));
    }

    let search: XraySearch = tree.search()?;
    let revision: XrayRevision = search.get_vfs().get_revision();

    if let Some(snapshot) = host.get_levels().find(name, revision) {
      return Ok(Self::new(snapshot, &search));
    }

    let source: LevelSource = GameFileSystem::create_level_source(name);
    let engine = tree.get_engine().clone();
    let derived: SessionDerived<SelectedLevel> = pool.install(|| {
      OpenedLevel::read(
        search.clone(),
        source,
        tree.get_roots().clone(),
        tree.get_dialect(),
        |_, _| engine,
      )
    })?;
    let snapshot: Arc<SessionSnapshot<SelectedLevel>> = Arc::new(SessionSnapshot {
      revision,
      inputs: derived.inputs,
      parts: derived.parts,
      ..SessionSnapshot::new(
        SessionId::generate(),
        SelectedLevel {
          derived_data: host.get_collision_cache().cloned(),
          ..derived.value
        },
      )
    });

    host.get_levels().insert(name, &snapshot);

    Ok(Self::new(snapshot, &search))
  }

  /// The level of `snapshot` with its start and weather, read through `search`.
  fn new(snapshot: Arc<SessionSnapshot<SelectedLevel>>, search: &XraySearch) -> Self {
    let start: Option<LevelStart> = LevelStartPart::get(&snapshot, search);
    // Kept with the level's parts, so the world's own read of the level's weather takes it from there; one that does
    // not read leaves the level unlit by any cycle, said once here.
    let environment: Option<Arc<LevelEnvironment>> = LevelEnvironmentPart::get(&snapshot, search)
      .inspect_err(|error| log::warn!("The level's weather does not read, so it plays none: {error}"))
      .ok();

    Self {
      snapshot,
      start,
      environment,
    }
  }

  pub fn get_snapshot(&self) -> &Arc<SessionSnapshot<SelectedLevel>> {
    &self.snapshot
  }

  /// Returns the environment, if it was read.
  pub(crate) fn get_environment(&self) -> Option<&Arc<LevelEnvironment>> {
    self.environment.as_ref()
  }

  /// Creates the level's visuals, for skeletons and shells alike, read through the host of `tree`, which the level was
  /// opened from, and the level's one cache of its visuals, which its drawn source reads too.
  pub(crate) fn create_visuals(&self, tree: &GameFileSystem) -> GameLevelVisuals {
    let visuals: Arc<GameVisualSource> = Arc::new(GameVisualSource {
      level: Arc::clone(&self.snapshot),
      host: Arc::clone(tree.get_host()),
    });

    GameLevelVisuals {
      skeletons: Arc::<GameVisualSource>::clone(&visuals),
      shells: visuals,
    }
  }

  /// Returns the player's start camera in engine space: the level start (an arrival or the actor's eye under open sky),
  /// else above the origin looking along `+z`.
  pub(crate) fn get_start_camera(&self) -> MovementCamera {
    let Some(start) = &self.start else {
      return MovementCamera::looking_at(
        Vec3::Y * Self::FALLBACK_HEIGHT,
        Vec3::new(0.0, Self::FALLBACK_HEIGHT, 1.0),
      );
    };
    // The start is in the renderer's space, which differs from the engine's only in `z`.
    let position: Vec3 = Vec3::from(convert_vector(&start.position));
    let direction: Vec3 = Vec3::from(convert_vector(&start.direction));

    MovementCamera::looking_at(position, position + direction)
  }
}
