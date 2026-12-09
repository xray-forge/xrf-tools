#![expect(
  unsafe_code,
  reason = "reads the processor topology and selects a thread's CPU sets through Win32"
)]

use std::mem::offset_of;

use windows::Win32::System::SystemInformation::{
  CACHE_RELATIONSHIP, GROUP_AFFINITY, GetLogicalProcessorInformationEx, GetSystemCpuSetInformation, RelationCache,
  SYSTEM_CPU_SET_INFORMATION, SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX,
};
use windows::Win32::System::Threading::{GetCurrentThread, SetThreadSelectedCpuSets};

use crate::thread::affinity::logical_processor::LogicalProcessor;

/// Windows' CPU sets: the topology it schedules by and the soft affinity a thread asks for, which the scheduler keeps
/// where it can without the hard limits of an affinity mask.
pub(crate) struct WindowsCpuSets;

impl WindowsCpuSets {
  /// Every logical processor with its CPU set, class and last-level cache; none where Windows answers neither.
  pub(crate) fn read() -> Vec<LogicalProcessor> {
    let caches: Vec<(u8, u32, Vec<GROUP_AFFINITY>)> = Self::read_caches();

    Self::read_buffer(|buffer, length, returned| {
      // SAFETY: `buffer` is `length` writable bytes or null with a length of nought, as the call asks.
      unsafe { GetSystemCpuSetInformation(buffer.map(<*mut u8>::cast), length, returned, None, None) }.as_bool()
    })
    .map(|buffer| {
      Self::get_entries(&buffer, offset_of!(SYSTEM_CPU_SET_INFORMATION, Size))
        .filter_map(|offset| Self::read_at::<SYSTEM_CPU_SET_INFORMATION>(&buffer, offset))
        .map(|information| {
          // SAFETY: every entry Windows returns here is a CPU set's, the union's one member.
          let set = unsafe { information.Anonymous.CpuSet };
          let group: u16 = set.Group;
          let index: u8 = set.LogicalProcessorIndex;
          // The innermost cache's level is the highest of those holding this processor: its last.
          let size: u32 = caches
            .iter()
            .filter(|(_, _, masks)| {
              masks
                .iter()
                .any(|mask| mask.Group == group && mask.Mask & (1 << index) != 0)
            })
            .max_by_key(|(level, ..)| *level)
            .map_or(0, |(_, size, _)| *size);

          LogicalProcessor {
            cpu_set: set.Id,
            efficiency_class: set.EfficiencyClass,
            last_level_cache: u32::from(set.LastLevelCacheIndex),
            last_level_cache_size: u64::from(size),
          }
        })
        .collect()
    })
    .unwrap_or_default()
  }

  /// Asks Windows to run the calling thread on `cpu_sets`, or anywhere where they are empty; whether it took them.
  pub(crate) fn select_for_current_thread(cpu_sets: &[u32]) -> bool {
    // SAFETY: the pseudo handle of the calling thread is always valid, and `cpu_sets` is read only for the call.
    unsafe { SetThreadSelectedCpuSets(GetCurrentThread(), cpu_sets) }.as_bool()
  }

  /// Every cache's level, bytes and the processors it serves.
  fn read_caches() -> Vec<(u8, u32, Vec<GROUP_AFFINITY>)> {
    Self::read_buffer(|buffer, _, returned| {
      // SAFETY: `buffer` is `*returned` writable bytes or null with a length of nought, as the call asks.
      unsafe { GetLogicalProcessorInformationEx(RelationCache, buffer.map(<*mut u8>::cast), returned) }.is_ok()
    })
    .map(|buffer| {
      let header: usize = offset_of!(SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX, Anonymous);
      let masks: usize = offset_of!(CACHE_RELATIONSHIP, Anonymous);

      Self::get_entries(&buffer, offset_of!(SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX, Size))
        .filter_map(|offset| {
          let cache: CACHE_RELATIONSHIP = Self::read_at(&buffer, offset + header)?;
          // Windows before 20H2 leaves the count nought and fills the one mask.
          let groups: usize = usize::from(cache.GroupCount.max(1));
          let affinities: Vec<GROUP_AFFINITY> = (0..groups)
            .filter_map(|group| Self::read_at(&buffer, offset + header + masks + group * size_of::<GROUP_AFFINITY>()))
            .collect();

          Some((cache.Level, cache.CacheSize, affinities))
        })
        .collect()
    })
    .unwrap_or_default()
  }

  /// What `fill` writes once asked for the length it needs: none where it fails.
  fn read_buffer(fill: impl Fn(Option<*mut u8>, u32, &mut u32) -> bool) -> Option<Vec<u8>> {
    let mut length: u32 = 0;

    fill(None, 0, &mut length);

    let mut buffer: Vec<u8> = vec![0; length as usize];

    fill(Some(buffer.as_mut_ptr()), length, &mut length).then(|| {
      buffer.truncate(length as usize);

      buffer
    })
  }

  /// The offsets of a buffer's variable-sized entries, each led by its size at `size_at`.
  fn get_entries(buffer: &[u8], size_at: usize) -> impl Iterator<Item = usize> + '_ {
    std::iter::successors(Some(0), move |offset: &usize| {
      Self::read_at::<u32>(buffer, offset + size_at)
        .filter(|size| *size > 0)
        .map(|size| offset + size as usize)
    })
    .take_while(|offset| *offset < buffer.len())
  }

  /// The `T` at `offset` of `buffer`, none where it runs past the end.
  fn read_at<T: Copy>(buffer: &[u8], offset: usize) -> Option<T> {
    let end: usize = offset.checked_add(size_of::<T>())?;

    // SAFETY: `offset..end` lies in `buffer`, and `T` is a plain Win32 struct any bytes are a value of, read unaligned.
    (end <= buffer.len()).then(|| unsafe { buffer.as_ptr().add(offset).cast::<T>().read_unaligned() })
  }
}
