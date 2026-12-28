use serde::Serialize;

use crate::report::crash_dump_frame::CrashDumpFrame;

/// Thread of the crashed program.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CrashDumpThread {
  pub id: u32,
  pub name: Option<String>,
  /// Whether this thread crashed or asked for the dump.
  pub is_crashed: bool,
  /// Calls, the innermost first.
  pub frames: Vec<CrashDumpFrame>,
}
