use xrf_fs::HostLinkPolicy;
use xrf_job::JobHandle;

/// Run options of an unpack or a directory extraction.
#[derive(Default)]
pub struct ArchiveExtractOptions {
  /// Handle for progress and cancellation.
  pub job: JobHandle,
  /// Treatment of links already below the destination.
  pub link_policy: HostLinkPolicy,
  /// Whether the run may replace files already below the destination, compared by name without case. An unforced run
  /// refuses before writing any file, and a forced one replaces none before every new file is whole.
  pub is_forced: bool,
}

impl ArchiveExtractOptions {
  /// Phase that creates the destination directories.
  pub const PHASE_PREPARE: &str = "prepare";

  /// Phase that writes the selected entries.
  pub const PHASE_WRITE: &str = "write";

  /// Phase that puts the written files in place.
  pub const PHASE_PUBLISH: &str = "publish";

  /// Returns the options reporting to and cancellable through `job`.
  pub fn with_job(self, job: JobHandle) -> Self {
    Self { job, ..self }
  }

  /// Returns the options with a policy for links below the destination.
  pub fn with_link_policy(self, link_policy: HostLinkPolicy) -> Self {
    Self { link_policy, ..self }
  }

  /// Returns the options with permission to replace files already below the destination.
  pub fn with_forced(self, is_forced: bool) -> Self {
    Self { is_forced, ..self }
  }
}
