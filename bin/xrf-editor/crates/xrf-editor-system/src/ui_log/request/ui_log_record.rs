use serde::{Deserialize, Serialize};
use xrf_editor_core::logging::UiLogEntry;

use crate::ui_log::UiLogLevel;

/// One webview log record.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UiLogRecord {
  pub level: UiLogLevel,
  /// Scope of the logger, written under the target `xrf_ui::<scope>`; an empty one is written under `xrf_ui`.
  pub scope: String,
  /// Time the webview logged the record, in milliseconds since the Unix epoch.
  pub time: u64,
  /// Text of the record, which may have several lines.
  pub message: String,
}

impl UiLogRecord {
  /// Returns the record in the form the UI log writes.
  pub(crate) fn as_entry(&self) -> UiLogEntry<'_> {
    UiLogEntry {
      level: self.level.into(),
      scope: &self.scope,
      time: self.time,
      message: &self.message,
    }
  }
}
