use crate::section::finding::EnvironmentFinding;
use crate::weather::WeatherCycle;

/// One cycle or effect read on its own, and what its own config says about it ([`crate::EnvironmentReader::read_cycle`]).
#[derive(Clone, Debug, PartialEq)]
pub struct EnvironmentCycleRead {
  pub cycle: WeatherCycle,
  /// The findings of the cycle's own config, sorted.
  pub findings: Vec<EnvironmentFinding>,
}
