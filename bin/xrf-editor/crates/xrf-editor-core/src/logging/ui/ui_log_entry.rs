use log::Level;

/// One webview record for [`crate::logging::UiLog::write`].
pub struct UiLogEntry<'a> {
  pub level: Level,
  /// Scope in the webview, written under the target `xrf_ui::<scope>`; an empty one is written under `xrf_ui`.
  pub scope: &'a str,
  /// Time the webview logged the record, in milliseconds since the Unix epoch.
  pub time: u64,
  /// Text of the record, which may have several lines.
  pub message: &'a str,
}
