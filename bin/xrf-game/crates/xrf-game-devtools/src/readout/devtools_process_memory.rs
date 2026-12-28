use xrf_process::ProcessMemory;

/// Process memory shown by the readout and the graphics panel; a figure is `None` when it cannot be read.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DevtoolsProcessMemory {
  /// Private committed bytes, resident or paged (Task Manager's "Commit size"); on macOS the physical footprint
  /// (Activity Monitor's "Memory").
  pub committed: Option<u64>,
  /// Resident bytes of the private working set (Task Manager's "Memory"); not read on macOS.
  pub working_set: Option<u64>,
}

impl From<ProcessMemory> for DevtoolsProcessMemory {
  fn from(memory: ProcessMemory) -> Self {
    Self {
      committed: Some(memory.committed),
      working_set: memory.private_working_set,
    }
  }
}
