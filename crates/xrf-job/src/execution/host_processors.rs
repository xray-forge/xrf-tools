use std::num::NonZeroUsize;
use std::thread;

/// Processors this process may run on.
///
/// On Windows `std::thread::available_parallelism` ignores the process's affinity, set by `start /affinity` or a job
/// object, so a narrower affinity mask is counted there. Elsewhere the standard library follows affinity and cgroup
/// quotas.
pub(crate) struct HostProcessors;

impl HostProcessors {
  /// Returns the number of processors this process may run on, or one when unknown.
  pub(crate) fn count() -> NonZeroUsize {
    let machine: NonZeroUsize = thread::available_parallelism().unwrap_or(NonZeroUsize::MIN);

    #[cfg(windows)]
    if let Some((process, system)) = Self::read_affinity() {
      return Self::confine(machine, process, system);
    }

    machine
  }

  /// Limits `machine` to the processors in the `process` mask when it is narrower than the `system` mask.
  ///
  /// Equal masks change nothing: they describe a single processor group, and both are zero for a process spanning
  /// several.
  #[cfg(any(windows, test))]
  fn confine(machine: NonZeroUsize, process: usize, system: usize) -> NonZeroUsize {
    if process == system {
      return machine;
    }

    NonZeroUsize::new(process.count_ones() as usize).map_or(machine, |allowed| allowed.min(machine))
  }

  /// Reads the affinity masks of this process and of the system, or `None` when Windows fails.
  #[cfg(windows)]
  #[expect(unsafe_code, reason = "reads the process's affinity through the Win32 API")]
  fn read_affinity() -> Option<(usize, usize)> {
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessAffinityMask};

    let mut process: usize = 0;
    let mut system: usize = 0;

    // SAFETY: the pseudo-handle names this process and both out-pointers are valid for the call.
    unsafe { GetProcessAffinityMask(GetCurrentProcess(), &raw mut process, &raw mut system) }.ok()?;

    Some((process, system))
  }
}

#[cfg(test)]
mod tests {
  use std::num::NonZeroUsize;

  use super::HostProcessors;

  fn count(value: usize) -> NonZeroUsize {
    NonZeroUsize::new(value).expect("test counts are not zero")
  }

  #[test]
  fn leaves_an_unconfined_process_the_whole_machine() {
    assert_eq!(
      HostProcessors::confine(count(32), u32::MAX as usize, u32::MAX as usize),
      count(32)
    );
  }

  #[test]
  fn counts_the_processors_a_narrower_mask_allows() {
    assert_eq!(
      HostProcessors::confine(count(32), 0xffff_0000, u32::MAX as usize),
      count(16)
    );
    assert_eq!(
      HostProcessors::confine(count(32), 0x1_0000, u32::MAX as usize),
      count(1)
    );
  }

  // Both masks are zero for a process spanning processor groups.
  #[test]
  fn reads_masks_that_say_nothing_as_no_confinement() {
    assert_eq!(HostProcessors::confine(count(128), 0, 0), count(128));
  }

  #[test]
  fn never_answers_more_than_the_machine() {
    assert_eq!(HostProcessors::confine(count(4), 0xff, 0xffff), count(4));
  }
}
