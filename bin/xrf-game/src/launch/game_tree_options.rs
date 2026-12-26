use std::path::{Path, PathBuf};

use xrf_directories::InstallLayout;
use xrf_error::{XrfError, XrfResult};

use crate::arguments::game_tree_arguments::GameTreeArguments;

/// Game tree of a run, and whether the data derived from it is cached.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameTreeOptions {
  /// X-Ray game tree root (`--root`); `None` for the executable's directory.
  pub root: Option<PathBuf>,
  /// Whether the run keeps derived data in the game's caches: false with `--no-cache`. The `cache.is_enabled` setting
  /// can turn caches off too, in a windowed run.
  pub is_caching: bool,
}

impl From<GameTreeArguments> for GameTreeOptions {
  fn from(arguments: GameTreeArguments) -> Self {
    let GameTreeArguments { root, no_cache } = arguments;

    Self {
      root,
      is_caching: !no_cache,
    }
  }
}

impl GameTreeOptions {
  /// Returns the tree's root: `--root`, else the executable's directory.
  ///
  /// # Errors
  ///
  /// Returns an error when no tree is named and the executable's directory cannot be found.
  pub fn read_root(&self) -> XrfResult<PathBuf> {
    if let Some(root) = &self.root {
      return Ok(root.clone());
    }

    InstallLayout::locate_executable()
      .map(|layout| layout.get_root().to_path_buf())
      .ok_or_else(|| XrfError::invalid("the executable's directory is unknown: name the game tree with --root <path>"))
  }

  /// Returns the directory of a shader export: `directory` when named, else `gamedata\shaders\xrf` under the tree.
  ///
  /// # Errors
  ///
  /// Returns an error when no directory is named and no tree is found ([`Self::read_root`]).
  pub fn read_shader_directory(&self, directory: Option<&Path>) -> XrfResult<PathBuf> {
    match directory {
      Some(directory) => Ok(directory.to_path_buf()),
      None => Ok(self.read_root()?.join("gamedata").join("shaders").join("xrf")),
    }
  }
}
