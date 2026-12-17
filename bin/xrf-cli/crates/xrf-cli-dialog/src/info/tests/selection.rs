//! Which files a sweep picks up.

use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_report::Status;
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayMountMode, XrayRoots};

use crate::info::dialog_sweep::DialogSweep;
use crate::info::dialog_sweep_result::DialogSweepResult;

const DIALOG: &str = r#"<game_dialogs><dialog id="d"><phrase_list><phrase id="0"><text>key</text></phrase></phrase_list></dialog></game_dialogs>"#;

/// A generated root declares no installation, so name the mode rather than letting Auto search upward.
fn roots(root: &Path) -> XrayRoots {
  XrayRoots::one(root.to_path_buf(), XrayMountMode::Directory)
}

fn create_root(name: &str) -> XrfResult<PathBuf> {
  let root: PathBuf = GeneratedResources::create_dir(&format!("dialog_info/selection/{name}"))?;

  Ok(root)
}

#[test]
fn sweeps_only_dialog_named_xml_in_a_directory() -> XrfResult {
  let root: PathBuf = create_root("selection")?;

  xrf_fs::write(root.join("dialogs.xml"), DIALOG)?;
  xrf_fs::write(root.join("dialogs_zaton.xml"), DIALOG)?;
  // A gameplay directory holds these beside the dialogs, and neither is dialog data.
  xrf_fs::write(root.join("info_zaton.xml"), "<game_information_portions/>")?;
  xrf_fs::write(root.join("npc_profile.xml"), "<game_profile_list/>")?;
  xrf_fs::write(root.join("dialogs.ltx"), "[section]")?;

  let result: DialogSweepResult = DialogSweep::new(&roots(&root), None).run()?;

  assert_eq!(result.stats.files, 2);
  assert_eq!(result.stats.dialogs, 2);
  assert!(result.report.checks().iter().all(|check| check.findings().is_empty()));

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn walks_nested_directories() -> XrfResult {
  let root: PathBuf = create_root("nested")?;
  let nested: PathBuf = root.join("gameplay");

  xrf_fs::create_dir_all(&nested)?;
  xrf_fs::write(root.join("dialogs.xml"), DIALOG)?;
  xrf_fs::write(nested.join("dialogs_jupiter.xml"), DIALOG)?;

  let result: DialogSweepResult = DialogSweep::new(&roots(&root), None).run()?;

  assert_eq!(result.stats.files, 2);

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn skips_rather_than_passes_a_directory_with_no_dialogs() -> XrfResult {
  let root: PathBuf = create_root("empty")?;

  xrf_fs::write(root.join("info_zaton.xml"), "<game_information_portions/>")?;

  let result: DialogSweepResult = DialogSweep::new(&roots(&root), None).run()?;

  assert_eq!(result.stats.files, 0);
  assert_eq!(result.stats.dialogs, 0);
  // Nothing was read, so nothing was judged. Reporting this as a pass is how a mistyped path gets
  // wired into CI and silently checks nothing.
  assert_eq!(result.report.status(), Status::Skipped);
  assert!(result.report.checks().iter().all(|check| check.findings().is_empty()));

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}
