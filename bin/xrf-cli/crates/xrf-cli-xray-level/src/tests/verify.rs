//! Tests what `xray-level verify` checks beyond the geometry and the AI map's graph.

use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_report::{CheckReport, Status};
use xrf_testing::GeneratedResources;

use crate::level_assets::LevelAssets;
use crate::verify::level_separator_verifier::LevelSeparatorVerifier;

#[test]
fn the_separator_check_skips_a_level_with_no_ai_map_and_leaves_its_spawn_list_unread() -> XrfResult {
  let directory: PathBuf = GeneratedResources::create_dir("level/verify/no_ai_map")?;

  // An unreadable list would fail the check if it were read; a multiplayer level may ship one and no AI map.
  xrf_fs::write(directory.join("level.spawn"), b"not a spawn list")?;

  let report: CheckReport = LevelSeparatorVerifier::verify(&LevelAssets::open_directory(&directory));

  assert_eq!(report.id().to_string(), "level.spawn.separators");
  assert_eq!(report.status(), Status::Skipped);
  assert!(report.findings().is_empty());

  Ok(())
}
