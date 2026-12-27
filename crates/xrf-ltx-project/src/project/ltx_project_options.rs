use std::sync::Arc;

use xrf_ltx::{LtxDialect, LtxStandardDialect};

/// Options for opening a project.
#[derive(Clone)]
pub struct LtxProjectOptions {
  /// Whether to load section schemes when the project opens.
  pub is_with_schemes_check: bool,
  /// Dialect that resolves this project's configs; standard LTX by default.
  pub dialect: Arc<dyn LtxDialect>,
  /// Whether resolved roots are kept for the life of the project; off by default.
  ///
  /// Turn it on for a session that reads the same root repeatedly. A resolved modded `system.ltx` is tens of megabytes,
  /// so a sweep over every root would end up holding the whole tree.
  pub is_caching_resolutions: bool,
}

impl Default for LtxProjectOptions {
  fn default() -> Self {
    Self {
      dialect: Arc::new(LtxStandardDialect),
      is_caching_resolutions: false,
      is_with_schemes_check: false,
    }
  }
}

impl LtxProjectOptions {
  pub fn new() -> Self {
    Self::default()
  }

  /// Sets the dialect that resolves configs.
  pub fn with_dialect(mut self, dialect: Arc<dyn LtxDialect>) -> Self {
    self.dialect = dialect;

    self
  }
}
