use crate::supply::supply_refusal::SupplyRefusal;

/// Result of supplying one owner.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SupplyReport {
  /// Number of items made.
  pub made: usize,
  /// Entities drawn that made no item, each once.
  pub refusals: Vec<SupplyRefusal>,
}
