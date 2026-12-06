/// Process memory shown by the readout and graphics panel: private commit, resident or paged (Task Manager's "Commit
/// size"), and the resident private working set (Task Manager's "Memory"). Each is `None` when unreadable.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DeveloperProcessMemory {
  /// Private committed bytes.
  pub committed: Option<u64>,
  /// Resident private bytes.
  pub working_set: Option<u64>,
}
