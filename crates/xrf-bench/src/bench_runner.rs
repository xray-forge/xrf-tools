use std::env;
use std::path::{Path, PathBuf};
use std::time::Duration;

use criterion::Criterion;

/// Shared Criterion settings: one timing, and a separate output directory per bench file.
pub struct BenchRunner;

impl BenchRunner {
  /// Duration of the warm-up before a measurement.
  const WARM_UP: Duration = Duration::from_secs(1);
  /// Duration of a measurement.
  const MEASUREMENT: Duration = Duration::from_secs(3);

  /// Creates the runner of the bench `bench` of `package`, taking Criterion's flags from the command line.
  ///
  /// Criterion files a baseline under its group and function alone, so the separate directory keeps equal group names
  /// of two crates apart.
  pub fn create(package: &str, bench: &str) -> Criterion {
    Criterion::default()
      .warm_up_time(Self::WARM_UP)
      .measurement_time(Self::MEASUREMENT)
      .output_directory(&Self::get_output_root().join(package).join(bench))
      .configure_from_args()
  }

  /// Returns Criterion's default output directory: `$CRITERION_HOME`, or `criterion` in the target directory.
  fn get_output_root() -> PathBuf {
    if let Some(home) = env::var_os("CRITERION_HOME") {
      return PathBuf::from(home);
    }

    env::var_os("CARGO_TARGET_DIR")
      .map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"),
        PathBuf::from,
      )
      .join("criterion")
  }
}
