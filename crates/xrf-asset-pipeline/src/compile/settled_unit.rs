use crate::compile::compiled_unit::CompiledUnit;
use crate::rule::AssetUnit;

/// What a compile made of one unit its record names: a unit of the plan, or one part of a level.
pub(crate) struct SettledUnit<'a> {
  /// The unit of the plan it is, or is a part of.
  pub(crate) unit: &'a AssetUnit,
  /// The key the record names it by.
  pub(crate) key: String,
  pub(crate) outcome: CompiledUnit,
}
