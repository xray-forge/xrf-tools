use xrf_job::JobHandle;

/// Options of a formatting run or check.
#[derive(Clone, Default)]
pub struct LtxFormatOptions {
  /// Job that receives progress and provides cancellation.
  pub job: JobHandle,
}

impl LtxFormatOptions {
  /// Phase a formatting run reports while it rewrites files.
  pub const PHASE_FORMAT: &'static str = "format";

  /// Phase a formatting check reports while it reads files without rewriting any.
  pub const PHASE_CHECK: &'static str = "check";

  /// Sets the job that receives progress and provides cancellation.
  pub fn with_job(mut self, job: JobHandle) -> Self {
    self.job = job;

    self
  }
}
