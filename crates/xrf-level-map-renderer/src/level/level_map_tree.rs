use std::sync::Arc;

use xrf_engine_target::{XrayEngineChoice, XrayEngineDetector};
use xrf_error::XrfResult;
use xrf_level_source::{LevelConfigs, LevelSource, OpenedLevel, SelectedLevel};
use xrf_session::{SessionDerived, SessionId, SessionSnapshot};
use xrf_vfs::{XrayRevision, XraySearch, XrayVfsHost};

use crate::level::LevelMapSource;

/// Trees of a game that levels are opened from.
#[derive(Clone)]
pub struct LevelMapTree {
  pub vfs: Arc<XrayVfsHost>,
  pub configs: LevelConfigs,
  /// Engine the levels are read and drawn as.
  pub engine: XrayEngineChoice,
}

impl LevelMapTree {
  /// Opens the level `source` names, with parallel reads on the current Rayon pool.
  ///
  /// # Errors
  ///
  /// Returns an error when the trees cannot be searched, or the level is missing or unreadable.
  pub fn open(&self, source: LevelSource) -> XrfResult<LevelMapSource> {
    let LevelConfigs { roots, dialect } = self.configs.clone();
    let search: XraySearch = self.vfs.search(&roots)?;
    let revision: XrayRevision = search.get_vfs().get_revision();
    let derived: SessionDerived<SelectedLevel> = OpenedLevel::read(search, source, roots, dialect, |search, roots| {
      self
        .engine
        .resolve(|| XrayEngineDetector::detect(roots, |logical_path| search.read(logical_path).ok()))
    })?;

    Ok(LevelMapSource::new(
      Arc::new(SessionSnapshot {
        revision,
        inputs: derived.inputs,
        parts: derived.parts,
        ..SessionSnapshot::new(SessionId::generate(), derived.value)
      }),
      Arc::clone(&self.vfs),
    ))
  }
}
