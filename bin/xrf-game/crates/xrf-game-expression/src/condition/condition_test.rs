use crate::operand::condition_operand::ConditionOperand;
use crate::syntax::comparison_operator::ComparisonOperator;
use crate::values::expression_context::ExpressionContext;
use crate::values::expression_value::ExpressionValue;

/// Test of a term. Only a comparison with a name, or with none, can hold without a value.
#[derive(Clone, Debug)]
pub(crate) enum ConditionTest {
  /// Boolean that is true.
  IsTrue(ConditionOperand),
  /// Integer compared with `value`.
  CompareInteger {
    operand: ConditionOperand,
    operator: ComparisonOperator,
    value: i32,
  },
  /// Number compared with `value`.
  CompareNumber {
    operand: ConditionOperand,
    operator: ComparisonOperator,
    value: f32,
  },
  /// Operand that names `definition`, or nothing for `None`; one that does not when not `is_equal`.
  CompareDefinition {
    operand: ConditionOperand,
    is_equal: bool,
    definition: Option<String>,
  },
  /// Draw below this share.
  Chance(f64),
}

impl ConditionTest {
  /// Returns what the test reads, or `None` for a draw.
  pub(crate) fn get_operand(&self) -> Option<&ConditionOperand> {
    match self {
      Self::IsTrue(operand)
      | Self::CompareInteger { operand, .. }
      | Self::CompareNumber { operand, .. }
      | Self::CompareDefinition { operand, .. } => Some(operand),
      Self::Chance(_) => None,
    }
  }

  /// Returns whether the test holds.
  pub(crate) fn holds(&self, context: &ExpressionContext<'_>) -> bool {
    match self {
      Self::IsTrue(operand) => operand.read(context) == Some(ExpressionValue::Boolean(true)),
      Self::CompareInteger {
        operand,
        operator,
        value,
      } => match operand.read(context) {
        Some(ExpressionValue::Integer(held)) => operator.accepts(held.cmp(value)),
        _ => false,
      },
      Self::CompareNumber {
        operand,
        operator,
        value,
      } => match operand.read(context) {
        Some(ExpressionValue::Number(held)) => held.partial_cmp(value).is_some_and(|order| operator.accepts(order)),
        _ => false,
      },
      Self::CompareDefinition {
        operand,
        is_equal,
        definition,
      } => (operand.read(context) == definition.as_deref().map(ExpressionValue::Definition)) == *is_equal,
      Self::Chance(share) => context.draw() < *share,
    }
  }

  /// Returns the value the test reads, for a person.
  pub(crate) fn describe_value(&self, context: &ExpressionContext<'_>) -> String {
    match self.get_operand() {
      Some(operand) => operand
        .read(context)
        .map_or_else(|| String::from("none"), |value| value.to_string()),
      None => format!("{:.3}", context.draw()),
    }
  }
}
