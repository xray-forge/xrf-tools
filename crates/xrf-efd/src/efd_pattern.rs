use serde::{Deserialize, Serialize};

use crate::efd_variable::EfdVariable;

/// Term of an evaluation function: the inputs it reads, as indices into the function's variable list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EfdPattern {
  pub variables: Vec<u32>,
}

impl EfdPattern {
  /// Bytes a pattern occupies before its indices.
  pub const FIXED_SIZE: u64 = 4;

  /// Returns the number of weights of this pattern, the product of its inputs' ranges.
  ///
  /// `None` when the pattern names an input past `variables`.
  pub fn get_complexity(&self, variables: &[EfdVariable]) -> Option<u64> {
    self.variables.iter().try_fold(1u64, |complexity, index| {
      variables
        .get(*index as usize)
        .map(|variable| complexity.saturating_mul(u64::from(variable.range)))
    })
  }

  /// Returns the index, within this pattern's own weights, that one bucketed value per function input selects.
  ///
  /// The values form one mixed-radix number, the pattern's first input most significant, as `dwfGetPatternIndex`
  /// (`xrGame/ef_pattern.h`) builds it. `None` when the pattern names an input past `variables` or `values`, or the
  /// index overflows a `u64`.
  pub fn get_index(&self, values: &[u32], variables: &[EfdVariable]) -> Option<u64> {
    self.variables.iter().try_fold(0u64, |index, input| {
      let input: usize = *input as usize;

      index
        .checked_mul(u64::from(variables.get(input)?.range))?
        .checked_add(u64::from(*values.get(input)?))
    })
  }
}
