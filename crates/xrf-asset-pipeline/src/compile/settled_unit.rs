use std::time::Duration;

use crate::compile::compile_unit::CompileUnit;
use crate::compile::compiled_unit::CompiledUnit;
use crate::rule::AssetUnit;

/// What a compile made of one unit its record names: a unit of the plan, or one part of a level.
pub(crate) struct SettledUnit<'a> {
  /// The unit of the plan it is, or is a part of.
  pub(crate) unit: &'a AssetUnit,
  /// The key the record names it by.
  pub(crate) key: String,
  pub(crate) outcome: CompiledUnit,
  /// How long it took to settle.
  pub(crate) duration: Duration,
}

impl<'a> SettledUnit<'a> {
  /// A unit of the plan recorded whole, under its own name, settled in `duration`.
  pub(crate) fn of(planned: &'a CompileUnit, outcome: CompiledUnit, duration: Duration) -> Self {
    Self {
      unit: &planned.unit,
      key: planned.unit.to_string(),
      outcome,
      duration,
    }
  }
}
