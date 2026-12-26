use std::path::Path;
use std::process::{Command, Output};
use std::sync::OnceLock;

use serde::Deserialize;

use crate::tests::game_crate_tiers::fixtures::game_root;
use crate::tests::game_crate_tiers::metadata::cargo_package::CargoPackage;

#[derive(Deserialize)]
pub(crate) struct CargoMetadata {
  pub(crate) packages: Vec<CargoPackage>,
}

impl CargoMetadata {
  fn read(root: &Path) -> Self {
    let output: Output = Command::new(env!("CARGO"))
      .args([
        "metadata",
        "--format-version",
        "1",
        "--no-deps",
        "--locked",
        "--offline",
        "--manifest-path",
      ])
      .arg(root.join("Cargo.toml"))
      .output()
      .expect("cargo metadata starts");

    assert!(
      output.status.success(),
      "cargo metadata failed with {}:\n{}",
      output.status,
      String::from_utf8_lossy(&output.stderr)
    );

    serde_json::from_slice(&output.stdout).expect("cargo metadata answers in its format")
  }

  pub(crate) fn read_game() -> &'static Self {
    static METADATA: OnceLock<CargoMetadata> = OnceLock::new();

    METADATA.get_or_init(|| Self::read(game_root()))
  }
}
