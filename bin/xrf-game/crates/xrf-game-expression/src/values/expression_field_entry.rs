use std::sync::Arc;

use xrf_game_serialization::StateSerialize;

use crate::values::expression_field_value::ExpressionFieldValue;

/// Field that holds a value.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct ExpressionFieldEntry {
  /// Name of the field.
  #[state(required)]
  pub field: Arc<str>,
  #[state(required)]
  pub value: ExpressionFieldValue,
}
