use serde::Serialize;
use sysinfo::{Pid, Process, System};

/// Memory use of one process.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProcessUsage {
  /// Physical memory the process occupies, in bytes.
  pub resident_memory: u64,
  /// Reserved address space in bytes, often several times the resident memory and no measure of real cost.
  pub virtual_memory: u64,
}

impl ProcessUsage {
  /// Reads the use of the process `pid`, or zeros when `system` does not list it.
  pub(crate) fn of(system: &System, pid: Pid) -> Self {
    Self {
      resident_memory: system.process(pid).map_or(0, Process::memory),
      virtual_memory: system.process(pid).map_or(0, Process::virtual_memory),
    }
  }
}
