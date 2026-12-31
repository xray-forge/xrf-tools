use std::path::PathBuf;

use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_fs::StagedBatch;

use crate::tree::model_import_report::ModelImportReport;

/// Converted models and motion banks, written beside their places at the destination and not yet put there.
pub struct StagedModelImport {
  pub(crate) batch: StagedBatch,
  /// Files an earlier import wrote for the same models and banks and this one does not, by their places.
  pub(crate) removed: BTreeMap<String, PathBuf>,
  pub(crate) report: ModelImportReport,
}

impl StagedModelImport {
  /// Puts every file in its place, and removes those of an earlier import that are stale beside them.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be replaced or removed. Those before it stay replaced.
  pub fn publish(self) -> XrfResult<ModelImportReport> {
    let mut report: ModelImportReport = self.report;

    self.batch.publish()?;

    for (place, file) in self.removed {
      xrf_fs::remove_file(&file)?;
      report.removed.push(place);
    }

    Ok(report)
  }
}
