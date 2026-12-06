use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_ltx::LtxDialect;
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_vfs::{XrayRoots, XraySearch};

use crate::level::SelectedLevel;

/// Game config access for a level, over the roots and dialect it was opened with.
#[derive(Clone)]
pub struct LevelConfigs {
  pub roots: XrayRoots,
  pub dialect: Arc<dyn LtxDialect>,
}

impl LevelConfigs {
  /// Game configs directory.
  pub(crate) const DIRECTORY: &'static str = "configs";

  /// Returns the configs `level` reads.
  pub(crate) fn of(level: &SelectedLevel) -> Self {
    Self {
      roots: level.roots.clone(),
      dialect: Arc::clone(&level.dialect),
    }
  }

  /// Opens the configs `search` reaches as a lazy project reading through `search`, so reads are recorded.
  ///
  /// # Errors
  ///
  /// Returns an error when the configs directory cannot be named.
  pub(crate) fn open(&self, search: &XraySearch) -> XrfResult<LtxProject> {
    LtxProject::open_lean_at_search_opt(
      self.roots.describe(),
      search,
      Some(Self::DIRECTORY),
      LtxProjectOptions::default().with_dialect(Arc::clone(&self.dialect)),
    )
    .map_err(|error| XrfError::new_invalid_error(format!("Failed to open the game's configs: {error}")))
  }
}
