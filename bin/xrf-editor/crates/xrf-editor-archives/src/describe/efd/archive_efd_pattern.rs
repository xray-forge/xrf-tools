use serde::Serialize;
use xray_efd::{EfdPattern, EfdVariable};

/// One term of an evaluation function.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveEfdPattern {
  /// Inputs the term reads, as positions in the function's variable list.
  pub variables: Vec<u32>,
  /// Number of weights of the term, the product of its inputs' ranges, which the file does not store. Absent when the
  /// term names an unknown input.
  pub weights: Option<u64>,
}

impl ArchiveEfdPattern {
  /// Describes every term of a function, in file order.
  pub fn of_all(patterns: &[EfdPattern], variables: &[EfdVariable]) -> Vec<Self> {
    patterns
      .iter()
      .map(|pattern| Self {
        variables: pattern.variables.clone(),
        weights: pattern.get_complexity(variables),
      })
      .collect()
  }
}
