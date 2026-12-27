use xrf_game_definition::DefinitionValue;
use xrf_game_expression::{ExpressionType, ExpressionValue};
use xrf_math::glam::Vec3;

/// Value a query answers.
pub trait GameFunctionValue: DefinitionValue {
  /// Type a condition compares the value as; `None` for one it cannot compare.
  const EXPRESSION_TYPE: Option<ExpressionType>;

  /// Returns the value as a condition compares it, of [`Self::EXPRESSION_TYPE`].
  fn to_expression_value(&self) -> Option<ExpressionValue<'static>>;
}

impl GameFunctionValue for f32 {
  const EXPRESSION_TYPE: Option<ExpressionType> = Some(ExpressionType::Number);

  fn to_expression_value(&self) -> Option<ExpressionValue<'static>> {
    Some(ExpressionValue::Number(*self))
  }
}

impl GameFunctionValue for u32 {
  const EXPRESSION_TYPE: Option<ExpressionType> = Some(ExpressionType::Integer);

  fn to_expression_value(&self) -> Option<ExpressionValue<'static>> {
    Some(ExpressionValue::Integer(i32::try_from(*self).unwrap_or(i32::MAX)))
  }
}

/// A condition cannot check a text it is compared with, so a misspelt one would never hold.
impl GameFunctionValue for String {
  const EXPRESSION_TYPE: Option<ExpressionType> = None;

  fn to_expression_value(&self) -> Option<ExpressionValue<'static>> {
    None
  }
}

impl GameFunctionValue for Vec3 {
  const EXPRESSION_TYPE: Option<ExpressionType> = None;

  fn to_expression_value(&self) -> Option<ExpressionValue<'static>> {
    None
  }
}
