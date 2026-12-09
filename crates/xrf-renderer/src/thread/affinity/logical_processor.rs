/// One logical processor as the operating system schedules it: a hardware thread of a core.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LogicalProcessor {
  /// The operating system's id for it, which a thread's CPU sets name (Windows' CPU set id).
  pub cpu_set: u32,
  /// How fast its core runs against the machine's others, higher faster: a hybrid CPU's performance cores over its
  /// efficiency cores, nought on a CPU whose cores are all alike.
  pub efficiency_class: u8,
  /// Which last-level cache it shares with others, the same number for every processor under that cache.
  pub last_level_cache: u32,
  /// Bytes the last-level cache holds.
  pub last_level_cache_size: u64,
}
