use serde::Serialize;

use crate::report::crash_dump_module::CrashDumpModule;
use crate::report::crash_dump_thread::CrashDumpThread;

/// Decoded dump of a crashed program.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CrashDumpReport {
  /// Operating system and processor.
  pub system: String,
  /// Reason of a native crash with its address, as the system names it; `None` for a dump the program asked for.
  pub reason: Option<String>,
  /// Threads, the crashed one first, then in the dump's order.
  pub threads: Vec<CrashDumpThread>,
  /// Modules that the stacks pass through, in the dump's order.
  pub modules: Vec<CrashDumpModule>,
}
