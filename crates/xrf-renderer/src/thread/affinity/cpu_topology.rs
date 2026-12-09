use std::collections::BTreeMap;

use crate::thread::affinity::logical_processor::LogicalProcessor;

/// The machine's logical processors with what decides where threads that share memory run best: how fast each one's
/// core is and which last-level cache it shares.
#[derive(Clone, Debug)]
pub(crate) struct CpuTopology {
  processors: Vec<LogicalProcessor>,
}

impl CpuTopology {
  /// Logical processors enough to record a frame on: one CCD of a two-CCD Ryzen held the sky view's frames at their
  /// median with all of them, so a cache domain this large is enough whatever share of the machine it is.
  const RECORDING_PROCESSORS: usize = 16;

  pub(crate) fn new(processors: Vec<LogicalProcessor>) -> Self {
    Self { processors }
  }

  /// The machine's topology as the operating system reports it: Windows' CPU sets with their caches, none elsewhere
  /// yet.
  pub(crate) fn read() -> Self {
    #[cfg(windows)]
    let processors: Vec<LogicalProcessor> = crate::thread::affinity::windows_cpu_sets::WindowsCpuSets::read();
    #[cfg(not(windows))]
    let processors: Vec<LogicalProcessor> = Vec::new();

    Self::new(processors)
  }

  pub(crate) fn get_processor_count(&self) -> usize {
    self.processors.len()
  }

  /// The CPU sets threads sharing a frame's memory are kept on: the fastest class's processors under one last-level
  /// cache, where they share the most processors, then the largest cache, then the lowest numbered. None where those are
  /// every processor (one cache and one class: nothing to keep apart), or fewer than half of them and than
  /// `RECORDING_PROCESSORS` (a hybrid's small performance cluster), too few to record a frame on beside what else runs.
  pub(crate) fn get_frame_cpu_sets(&self) -> Option<Vec<u32>> {
    let fastest: u8 = self
      .processors
      .iter()
      .map(|processor| processor.efficiency_class)
      .max()?;
    let mut domains: BTreeMap<u32, Vec<&LogicalProcessor>> = BTreeMap::new();

    for processor in self
      .processors
      .iter()
      .filter(|processor| processor.efficiency_class == fastest)
    {
      domains.entry(processor.last_level_cache).or_default().push(processor);
    }

    let rank = |domain: &[&LogicalProcessor]| (domain.len(), domain[0].last_level_cache_size);
    let domain: Vec<&LogicalProcessor> = domains
      .into_values()
      .reduce(|best, next| if rank(&next) > rank(&best) { next } else { best })?;
    let count: usize = self.processors.len();
    let is_enough: bool = domain.len() * 2 >= count || domain.len() >= Self::RECORDING_PROCESSORS;

    (domain.len() < count && is_enough).then(|| domain.iter().map(|processor| processor.cpu_set).collect())
  }
}
