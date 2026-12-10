use std::env;
use std::path::{Path, PathBuf};
use std::time::Duration;

use criterion::Criterion;

/// What every bench of the workspace runs with: one timing, and a directory of its own for what it saves.
pub struct BenchRunner;

impl BenchRunner {
  /// How long a bench runs before it is measured, and for how long it is.
  const WARM_UP: Duration = Duration::from_secs(1);
  const MEASUREMENT: Duration = Duration::from_secs(3);

  /// The runner of the bench `bench` of `package`, taking Criterion's own flags from the command line.
  ///
  /// Criterion files a saved baseline under the group and the function alone, so two crates benching a group of one name
  /// would compare against each other's; here each bench file has its own directory.
  pub fn create(package: &str, bench: &str) -> Criterion {
    Criterion::default()
      .warm_up_time(Self::WARM_UP)
      .measurement_time(Self::MEASUREMENT)
      .output_directory(&Self::get_output_root().join(package).join(bench))
      .configure_from_args()
  }

  /// Where Criterion would save by itself: `$CRITERION_HOME`, or `criterion` in the target directory.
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
