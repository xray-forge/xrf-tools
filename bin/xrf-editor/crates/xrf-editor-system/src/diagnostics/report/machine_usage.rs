use serde::Serialize;
use sysinfo::System;

/// Memory use of the whole machine.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MachineUsage {
  /// Physical memory used by all processes, in bytes.
  pub used_memory: u64,
  /// Physical memory available for new allocations, in bytes. It includes cache the system can reclaim, so it is not
  /// the total minus the used memory.
  pub available_memory: u64,
}

impl MachineUsage {
  /// Reads the machine's use from a refreshed `system`.
  pub(crate) fn of(system: &System) -> Self {
    Self {
      used_memory: system.used_memory(),
      available_memory: system.available_memory(),
    }
  }
}
