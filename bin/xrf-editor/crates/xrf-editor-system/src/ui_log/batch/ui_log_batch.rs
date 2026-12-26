use xrf_editor_core::TauriResult;
use xrf_editor_core::logging::UiLog;

use crate::ui_log::UiLogRecord;

/// Webview records in the order they were logged, at most [`Self::MAX_RECORDS`].
pub(crate) struct UiLogBatch {
  records: Vec<UiLogRecord>,
}

impl UiLogBatch {
  /// Largest number of records in one call. The webview batches its log, so a burst costs only a few calls.
  pub(crate) const MAX_RECORDS: usize = 512;

  /// Creates a batch of `records`.
  ///
  /// # Errors
  ///
  /// Returns an error for more than [`Self::MAX_RECORDS`] records.
  pub(crate) fn new(records: Vec<UiLogRecord>) -> TauriResult<Self> {
    match records.len() > Self::MAX_RECORDS {
      true => Err(format!(
        "A UI log batch of {} records is over the {} one call takes",
        records.len(),
        Self::MAX_RECORDS
      )),
      false => Ok(Self { records }),
    }
  }

  /// Writes the records to `log` in order, filtering each one again.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be written; the records before the failed one stay written.
  pub(crate) fn write_to(&self, log: &UiLog) -> TauriResult {
    for record in &self.records {
      log
        .write(&record.as_entry())
        .map_err(|error| format!("Could not write the UI log: {error}"))?;
    }

    Ok(())
  }
}
