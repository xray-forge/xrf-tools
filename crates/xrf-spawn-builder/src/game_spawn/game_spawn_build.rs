use xrf_report::Report;
use xrf_spawn::SpawnFile;

/// A built game spawn and the report of its warnings.
pub struct GameSpawnBuild {
  pub spawn: SpawnFile,
  pub report: Report,
}
