use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_game_state::GameLevelVisuals;
use xrf_job::parallel::ThreadPool;
use xrf_level_source::{LevelEntry, LevelEnvironment, LevelEnvironmentPart, LevelSource, OpenedLevel, SelectedLevel};
use xrf_session::{SessionDerived, SessionId, SessionSnapshot};
use xrf_vfs::{XrayRevision, XraySearch};

use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::level::game_visual_source::GameVisualSource;

/// Level opened from the game tree, with its environment when it reads.
pub struct GameLevel {
  snapshot: Arc<SessionSnapshot<SelectedLevel>>,
  environment: Option<Arc<LevelEnvironment>>,
}

impl GameLevel {
  /// Lists the names of `tree`'s levels that have geometry, sorted.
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

  /// Opens level `name` of `host`'s tree with parallel reads on `pool`. Shares the session of an open level that is
  /// still held, unless the tree changed since.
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
          derived_data: host.get_derived_data().cloned(),
          ..derived.value
        },
      )
    });

    host.get_levels().insert(name, &snapshot);

    Ok(Self::new(snapshot, &search))
  }

  /// Creates the level of `snapshot`, reading its weather through `search`.
  fn new(snapshot: Arc<SessionSnapshot<SelectedLevel>>, search: &XraySearch) -> Self {
    // Kept with the level's parts, so later reads share it. A failure leaves the level without a weather cycle and is
    // logged only here.
    let environment: Option<Arc<LevelEnvironment>> = LevelEnvironmentPart::get(&snapshot, search)
      .inspect_err(|error| log::warn!("The level's weather does not read, so it plays none: {error}"))
      .ok();

    Self { snapshot, environment }
  }

  pub fn get_snapshot(&self) -> &Arc<SessionSnapshot<SelectedLevel>> {
    &self.snapshot
  }

  /// Returns the environment, if it read.
  pub(crate) fn get_environment(&self) -> Option<&Arc<LevelEnvironment>> {
    self.environment.as_ref()
  }

  /// Creates the reader of the level's visuals, for skeletons and shells, over the host of `tree`. It shares the visual
  /// cache of the drawn level.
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
}
