/// Logical processor: one hardware thread of a core.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LogicalProcessor {
  /// Windows' CPU set id, as [`crate::CpuSets`] takes it.
  pub cpu_set: u32,
  /// Relative speed of the core, higher is faster: performance cores rank above efficiency cores, and equal cores are
  /// 0.
  pub efficiency_class: u8,
  /// Id of the last-level cache, equal for every processor that shares it.
  pub last_level_cache: u32,
  /// Size of the last-level cache, in bytes.
  pub last_level_cache_size: u64,
}
