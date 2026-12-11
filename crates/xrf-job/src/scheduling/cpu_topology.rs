use std::collections::BTreeMap;

use crate::scheduling::cpu_sets::CpuSets;
use crate::scheduling::logical_processor::LogicalProcessor;

/// The machine's logical processors with what decides where threads that share memory run best: how fast each one's
/// core is and which last-level cache it shares.
#[derive(Clone, Debug)]
pub struct CpuTopology {
  processors: Vec<LogicalProcessor>,
}

impl CpuTopology {
  pub fn new(processors: Vec<LogicalProcessor>) -> Self {
    Self { processors }
  }

  /// The machine's topology as the operating system reports it: Windows' CPU sets with their caches, none elsewhere
  /// yet.
  pub fn read() -> Self {
    #[cfg(windows)]
    let processors: Vec<LogicalProcessor> = crate::scheduling::windows_cpu_sets::WindowsCpuSets::read();
    #[cfg(not(windows))]
    let processors: Vec<LogicalProcessor> = Vec::new();

    Self::new(processors)
  }

  pub fn get_processor_count(&self) -> usize {
    self.processors.len()
  }

  /// The CPU sets of the fastest class's processors under one last-level cache, for threads sharing memory: where they
  /// share the most processors, then the largest cache, then the lowest numbered. None where those are every processor
  /// (one cache and one class: nothing to keep apart), or fewer than half of them and than `enough` (a hybrid's small
  /// performance cluster), too few for the threads beside what else runs.
  pub fn get_fastest_cache_domain(&self, enough: usize) -> Option<CpuSets> {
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
    let is_enough: bool = domain.len() * 2 >= count || domain.len() >= enough;

    (domain.len() < count && is_enough)
      .then(|| CpuSets::new(domain.iter().map(|processor| processor.cpu_set).collect()))
  }
}
