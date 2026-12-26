use std::time::Duration;

use crate::compile::compile_unit::CompileUnit;
use crate::compile::compiled_unit::CompiledUnit;
use crate::rule::AssetUnit;

/// Result of settling one recorded unit: a unit of the plan, or one part of a level.
pub(crate) struct SettledUnit<'a> {
  /// Unit of the plan that it is, or is a part of.
  pub(crate) unit: &'a AssetUnit,
  /// Key in the record.
  pub(crate) key: String,
  pub(crate) outcome: CompiledUnit,
  /// Time it took to settle.
  pub(crate) duration: Duration,
}

impl<'a> SettledUnit<'a> {
  /// Creates the result of a unit of the plan that is recorded whole, under its own key.
  pub(crate) fn of(planned: &'a CompileUnit, outcome: CompiledUnit, duration: Duration) -> Self {
    Self {
      unit: &planned.unit,
      key: planned.unit.to_string(),
      outcome,
      duration,
    }
  }
}
