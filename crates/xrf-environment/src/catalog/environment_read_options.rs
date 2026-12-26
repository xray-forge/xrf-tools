use xrf_engine_target::XrayEngine;
use xrf_job::JobHandle;

/// Options of an environment read.
#[derive(Clone, Default)]
pub struct EnvironmentReadOptions {
  /// The engine the configs are read as.
  pub engine: XrayEngine,
  /// The job the read reports its progress to and is cancelled by.
  pub job: JobHandle,
  /// Whether each section records where its keys' values came from, so that an edit can be written back there. Such a
  /// read resolves every config afresh instead of through the project's cache.
  pub is_explained: bool,
}

impl EnvironmentReadOptions {
  pub fn with_engine(mut self, engine: XrayEngine) -> Self {
    self.engine = engine;
    self
  }

  pub fn with_job(mut self, job: JobHandle) -> Self {
    self.job = job;
    self
  }

  pub fn with_explained(mut self, is_explained: bool) -> Self {
    self.is_explained = is_explained;
    self
  }
}
