/// Process memory shown by the readout and graphics panel: private commit, resident or paged (Task Manager's "Commit
/// size"), and the resident private working set (Task Manager's "Memory"). On macOS the first is the physical footprint
/// (Activity Monitor's "Memory") and the second is not read. Each is `None` when unreadable.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DevtoolsProcessMemory {
  /// Private committed bytes; the physical footprint on macOS.
  pub committed: Option<u64>,
  /// Resident private bytes.
  pub working_set: Option<u64>,
}
