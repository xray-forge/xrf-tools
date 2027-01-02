use crate::operand::expression_read::ExpressionRead;
use crate::values::expression_context::ExpressionContext;
use crate::values::expression_value::ExpressionValue;

/// Value that a term compares its operand with.
#[derive(Clone, Debug)]
pub(crate) enum ConditionValue {
  /// The word `none`.
  None,
  Integer(i32),
  Number(f32),
  /// Name of a definition.
  Definition(String),
  /// Value that is read too, each time the term is evaluated.
  Read(ExpressionRead),
}

impl ConditionValue {
  /// Returns what it reads, if it reads anything.
  pub(crate) fn get_read(&self) -> Option<&ExpressionRead> {
    match self {
      Self::Read(read) => Some(read),
      _ => None,
    }
  }

  /// Returns the value now, or `None` when there is none.
  pub(crate) fn read<'a>(&'a self, context: &'a ExpressionContext<'_>) -> Option<ExpressionValue<'a>> {
    match self {
      Self::None => None,
      Self::Integer(value) => Some(ExpressionValue::Integer(*value)),
      Self::Number(value) => Some(ExpressionValue::Number(*value)),
      Self::Definition(name) => Some(ExpressionValue::Definition(name)),
      Self::Read(read) => read.find(context.values, &context.fields),
    }
  }
}
