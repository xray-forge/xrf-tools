use std::path::Path;
use std::sync::Arc;

use xrf_cache::DerivedDataCache;
use xrf_error::XrfResult;
use xrf_game_config::ConfigSource;
use xrf_game_state::GameDefinitions;
use xrf_job::parallel::ThreadPool;
use xrf_model_definition::ModelDefinitions;
use xrf_sound_definition::SoundDefinitions;

use crate::host::game_configs::GameConfigs;
use crate::host::game_definition_files::GameDefinitionFiles;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;

/// Host of the run, built once and kept for every game: the game's tree data and the view parts' host.
pub struct GameRunHost<P: GameLoadParts> {
  pub game: Arc<GameHost>,
  pub parts: Arc<P::Host>,
}

impl<P: GameLoadParts> GameRunHost<P> {
  /// Builds the host of the tree at `root` on `pool`, with its `derived_data`. It mounts the tree and reads the configs
  /// and definitions, then the materials and the parts' host in parallel with `beside`, whose result it returns too.
  ///
  /// # Errors
  ///
  /// Returns an error for a tree that does not mount, and for configs, definitions, materials or a required part that
  /// do not read.
  pub(crate) fn open<T: Send>(
    root: &Path,
    derived_data: Option<Arc<dyn DerivedDataCache>>,
    pool: &ThreadPool,
    progress: &GameLoadProgress,
    beside: impl FnOnce(&GameFileSystem, &GameDefinitions) -> T + Send,
  ) -> XrfResult<(Self, T)> {
    let tree: GameFileSystem = progress.run(GameLoadStage::Tree, || pool.install(|| GameFileSystem::mount(root)))?;
    // Read first, so an invalid definition fails the load early.
    let configs: GameConfigs = tree.open_configs()?;
    let sounds: GameDefinitionFiles<SoundDefinitions> = GameDefinitionFiles::read_sounds(&tree)?;
    let mut game: GameDefinitionFiles<GameDefinitions> =
      GameDefinitionFiles::read(&tree, Some(configs.get_system()), &sounds.definitions)?;
    let models: GameDefinitionFiles<ModelDefinitions> = GameDefinitionFiles::read_models(&tree)?;

    // A refusal names the failures of all.
    game.issues.append(sounds.issues);
    game.issues.append(models.issues);

    let definitions: GameDefinitions = game.into_definitions()?;
    let ((materials, parts), beside) = pool.join(
      || {
        xrf_profiler::scope!("load host");
        pool.join(|| tree.read_materials(), || P::read_host(&tree, &configs, &definitions))
      },
      || beside(&tree, &definitions),
    );
    let host: Self = Self {
      parts: Arc::new(parts?),
      game: Arc::new(
        GameHost::new(tree, configs, materials?)
          .with_definitions(definitions)
          .with_sound_definitions(sounds.definitions)
          .with_derived_data(derived_data),
      ),
    };

    Ok((host, beside))
  }
}

/// Shares both hosts, for any parts `P`.
impl<P: GameLoadParts> Clone for GameRunHost<P> {
  fn clone(&self) -> Self {
    Self {
      game: Arc::clone(&self.game),
      parts: Arc::clone(&self.parts),
    }
  }
}
