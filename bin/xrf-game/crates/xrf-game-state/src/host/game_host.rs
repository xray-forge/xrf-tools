use std::path::Path;
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_gamemtl::GameMtlFile;
use xrf_job::parallel::ThreadPool;

use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;

/// Tree data the game reads once and keeps for every game and level: the mounted tree, its configs and game
/// materials. It outlives each game and level.
pub struct GameHost {
  tree: GameFileSystem,
  configs: Arc<GameConfigs>,
  materials: Arc<GameMtlFile>,
}

impl GameHost {
  /// Creates the host of `tree` with its `configs` and `materials`.
  pub fn new(tree: GameFileSystem, configs: GameConfigs, materials: GameMtlFile) -> Self {
    Self {
      tree,
      configs: Arc::new(configs),
      materials: Arc::new(materials),
    }
  }

  /// Opens the host of the tree at `root`: the tree mounted, then its configs opened beside its material library read,
  /// on `pool`.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree does not mount, else when its configs do not open, else when its material library
  /// does not read.
  pub fn open(root: &Path, pool: &ThreadPool) -> XrfResult<Self> {
    let tree: GameFileSystem = GameFileSystem::mount(root)?;
    let (configs, materials): (XrfResult<GameConfigs>, XrfResult<GameMtlFile>) = pool.join(
      || {
        xrf_profiler::scope!("load host");
        tree.open_configs()
      },
      || tree.read_materials(),
    );
    let configs: GameConfigs = configs?;
    let materials: GameMtlFile = materials?;

    Ok(Self::new(tree, configs, materials))
  }

  pub fn get_file_system(&self) -> &GameFileSystem {
    &self.tree
  }

  pub fn get_configs(&self) -> &Arc<GameConfigs> {
    &self.configs
  }

  pub fn get_materials(&self) -> &Arc<GameMtlFile> {
    &self.materials
  }
}
