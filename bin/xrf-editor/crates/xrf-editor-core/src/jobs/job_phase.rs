/// Common names of job phases, for the work before or beside a job's main one.
pub struct JobPhase;

impl JobPhase {
  /// Opening and reading the job's inputs.
  pub const PREPARE: &'static str = "prepare";

  /// Reading the content the job converts.
  pub const READ: &'static str = "read";

  /// Writing the job's output.
  pub const WRITE: &'static str = "write";
}
