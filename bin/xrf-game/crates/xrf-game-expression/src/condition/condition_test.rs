use crate::syntax::comparison_operator::ComparisonOperator;
use crate::values::expression_context::ExpressionContext;
use crate::values::expression_value::ExpressionValue;

/// Test of a term.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ConditionTest {
  /// Boolean fact that is true.
  IsTrue { fact: u32 },
  /// Integer fact compared with `value`.
  CompareInteger {
    fact: u32,
    operator: ComparisonOperator,
    value: i32,
  },
  /// Fact that names `definition`, or nothing for `None`; one that does not when not `is_equal`.
  CompareDefinition {
    fact: u32,
    is_equal: bool,
    definition: Option<String>,
  },
  /// Draw below this share.
  Chance(f64),
}

impl ConditionTest {
  /// Returns whether the test holds.
  pub(crate) fn holds(&self, context: &ExpressionContext<'_>) -> bool {
    match self {
      Self::IsTrue { fact } => context.values.get(*fact) == Some(ExpressionValue::Boolean(true)),
      Self::CompareInteger { fact, operator, value } => match context.values.get(*fact) {
        Some(ExpressionValue::Integer(held)) => operator.accepts(held.cmp(value)),
        _ => false,
      },
      Self::CompareDefinition {
        fact,
        is_equal,
        definition,
      } => (context.values.get(*fact) == definition.as_deref().map(ExpressionValue::Definition)) == *is_equal,
      Self::Chance(share) => context.draw() < *share,
    }
  }

  /// Returns the value the test reads, for a person.
  pub(crate) fn describe_value(&self, context: &ExpressionContext<'_>) -> String {
    match self {
      Self::IsTrue { fact } | Self::CompareInteger { fact, .. } | Self::CompareDefinition { fact, .. } => context
        .values
        .get(*fact)
        .map_or_else(|| String::from("none"), |value| value.to_string()),
      Self::Chance(_) => format!("{:.3}", context.draw()),
    }
  }
}
