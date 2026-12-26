//! Current memory use and run time of the application.

use serde::Serialize;
use sysinfo::{Pid, System};
use xrf_logging::ProcessStart;
use xrf_units::duration_to_millis;

use crate::diagnostics::report::{DescendantUsage, MachineUsage, ProcessUsage};

/// One reading of the application's memory use and run time.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RuntimeSnapshot {
  /// Start time of the process, in milliseconds since the Unix epoch.
  pub started_at: u64,
  /// Run time in milliseconds, from a monotonic clock.
  pub uptime: u64,
  /// Use of the backend process.
  pub process: ProcessUsage,
  /// Use of the processes below it, which are the webview's.
  pub descendants: DescendantUsage,
  /// Use of the whole machine, for comparison.
  pub machine: MachineUsage,
}

impl RuntimeSnapshot {
  /// Reads a snapshot of the process `pid` from a refreshed `system`.
  pub(crate) fn read(system: &System, pid: Pid) -> Self {
    Self {
      started_at: ProcessStart::get_started_at(),
      uptime: duration_to_millis(ProcessStart::get_uptime()),
      process: ProcessUsage::of(system, pid),
      descendants: DescendantUsage::sum(system, pid),
      machine: MachineUsage::of(system),
    }
  }
}
