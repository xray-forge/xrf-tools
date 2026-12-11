use xrf_job::JobHandle;

/// How a compile of a whole gamedata runs.
#[derive(Clone, Default)]
pub struct GamedataCompileOptions {
  pub job: JobHandle,
  /// The version of the tools the record names.
  pub tool: String,
}
