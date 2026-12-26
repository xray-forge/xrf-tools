use xrf_collections::BTreeMap;

use crate::scheduling::cpu_sets::CpuSets;
use crate::scheduling::logical_processor::LogicalProcessor;

/// Logical processors of the machine, with their core speed and last-level cache.
#[derive(Clone, Debug)]
pub struct CpuTopology {
  processors: Vec<LogicalProcessor>,
}

impl CpuTopology {
  pub fn new(processors: Vec<LogicalProcessor>) -> Self {
    Self { processors }
  }

  /// Reads the topology from the operating system; empty outside Windows.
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

  /// Returns the fastest processors under one last-level cache, for threads that share memory.
  ///
  /// Among the processors of the highest efficiency class it picks the cache serving the most of them, then the largest
  /// cache, then the lowest number. Returns `None` when that is every processor, or when it is both less than half of
  /// them and fewer than `enough`, as on a hybrid CPU with few performance cores.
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
