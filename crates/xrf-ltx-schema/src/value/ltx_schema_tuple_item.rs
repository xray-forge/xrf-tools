use crate::value::ltx_schema_type::LtxSchemaType;

/// Value at one place of a tuple.
#[derive(Clone, Debug, PartialEq)]
pub struct LtxSchemaTupleItem {
  pub value: LtxSchemaType,
  /// Whether the tuple may end before this value.
  pub is_optional: bool,
}
