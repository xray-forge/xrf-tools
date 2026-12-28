use xray_spawn::SpawnFile;
use xrf_report::Report;

/// A built game spawn and the report of its warnings.
pub struct GameSpawnBuild {
  pub spawn: SpawnFile,
  pub report: Report,
}
