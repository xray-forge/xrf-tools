use xrf_report::Report;
use xrf_spawn::SpawnFile;

/// A built game spawn and its report of what the build let through.
pub struct GameSpawnBuild {
  pub spawn: SpawnFile,
  pub report: Report,
}
