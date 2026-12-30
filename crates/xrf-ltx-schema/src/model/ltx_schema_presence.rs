use xrf_ltx::LtxValue;

/// Whether a field must be written.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum LtxSchemaPresence {
  /// The field must be written. A part is needed only when a field inside it is.
  #[default]
  Required,
  /// The field may be left out, and then has no value.
  Optional,
  /// The field may be left out, and then has this value.
  Default(LtxValue),
}
