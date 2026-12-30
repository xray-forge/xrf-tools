/// Word that an `enum` takes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LtxSchemaEnumValue {
  pub name: String,
  /// Description for a person, empty when none is written.
  pub description: String,
}
