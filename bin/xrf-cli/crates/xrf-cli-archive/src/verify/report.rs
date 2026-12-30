use serde::Serialize;
use xrf_report::Report;
use xrf_vfs::{XrayPathCollision, XrayShadowingEntry};

use crate::verify::archive_verify_override_report::ArchiveVerifyOverrideReport;

/// Report of `archive verify`: the verdict beside the set's overrides and unreachable entries.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArchiveVerifyReport {
  checked: usize,
  /// Engine paths the set holds more than once; not part of the verdict.
  overrides: Vec<ArchiveVerifyOverrideReport>,
  /// Entries no engine lookup can reach; not part of the verdict.
  ///
  /// This command judges whether payloads read back; `xray-gamedata verify` judges whether a project's files can be
  /// reached.
  unreachable: Vec<XrayPathCollision>,
  #[serde(flatten)]
  report: Report,
}

impl ArchiveVerifyReport {
  /// Creates the report of `checked` entries judged by `report`.
  ///
  /// Overrides and unreachable entries are not defects: a set full of working patches still passes.
  pub(crate) fn new(
    checked: usize,
    overrides: &[XrayShadowingEntry],
    unreachable: Vec<XrayPathCollision>,
    report: Report,
  ) -> Self {
    Self {
      checked,
      overrides: overrides.iter().map(ArchiveVerifyOverrideReport::from).collect(),
      unreachable,
      report,
    }
  }
}
