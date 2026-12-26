use xrf_job::JobHandle;

use crate::project::verify::ltx_verify_listener::LtxVerifyListener;

/// Options of a verification run.
#[derive(Clone, Default)]
pub struct LtxVerifyOptions {
  /// Job that receives progress and provides cancellation.
  pub job: JobHandle,
  /// Listener of each checked field; none by default.
  pub listener: Option<LtxVerifyListener>,
}

impl LtxVerifyOptions {
  /// Phase a verification reports while it checks project files against their schemes.
  pub const PHASE_VERIFY: &'static str = "verify";

  /// Sets the job that receives progress and provides cancellation.
  pub fn with_job(mut self, job: JobHandle) -> Self {
    self.job = job;

    self
  }

  /// Sets the listener of the run's events, or removes it.
  pub fn with_listener(mut self, listener: Option<LtxVerifyListener>) -> Self {
    self.listener = listener;

    self
  }
}
