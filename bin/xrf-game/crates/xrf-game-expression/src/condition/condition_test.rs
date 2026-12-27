use crate::operand::condition_operand::ConditionOperand;
use crate::operand::expression_entity::ExpressionEntity;
use crate::syntax::comparison_operator::ComparisonOperator;
use crate::values::expression_context::ExpressionContext;
use crate::values::expression_value::ExpressionValue;

/// Test of a term. Only a comparison with a name, an entity or none can hold without a value.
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
  /// Operand that is the `other` entity, or nobody for `None`; one that is not when not `is_equal`. An operand that is
  /// nobody equals `None` alone, so two entities missing are not the same.
  CompareEntity {
    operand: ConditionOperand,
    is_equal: bool,
    other: Option<ExpressionEntity>,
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
      | Self::CompareDefinition { operand, .. }
      | Self::CompareEntity { operand, .. } => Some(operand),
      Self::Chance(_) => None,
    }
  }

  /// Returns the entities it names.
  pub(crate) fn list_entities(&self) -> impl Iterator<Item = ExpressionEntity> {
    let compared: Option<ExpressionEntity> = match self {
      Self::CompareEntity { other, .. } => *other,
      _ => None,
    };

    self
      .get_operand()
      .and_then(ConditionOperand::get_entity)
      .into_iter()
      .chain(compared)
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
      Self::CompareEntity {
        operand,
        is_equal,
        other,
      } => {
        let held: Option<ExpressionValue<'_>> = operand.read(context);
        let is_same: bool = match other {
          Some(other) => held.is_some() && held == Self::read_entity(*other, context),
          None => held.is_none(),
        };

        is_same == *is_equal
      }
      Self::Chance(share) => context.draw() < *share,
    }
  }

  /// Returns the value the test reads, for a person, and the entity it compares it with: `7311 and 0`.
  pub(crate) fn describe_value(&self, context: &ExpressionContext<'_>) -> String {
    let describe = |value: Option<ExpressionValue<'_>>| -> String {
      value.map_or_else(|| String::from("none"), |value| value.to_string())
    };

    match (self, self.get_operand()) {
      (
        Self::CompareEntity {
          operand,
          other: Some(other),
          ..
        },
        _,
      ) => format!(
        "{} and {}",
        describe(operand.read(context)),
        describe(Self::read_entity(*other, context))
      ),
      (_, Some(operand)) => describe(operand.read(context)),
      (_, None) => format!("{:.3}", context.draw()),
    }
  }

  fn read_entity<'a>(entity: ExpressionEntity, context: &ExpressionContext<'a>) -> Option<ExpressionValue<'a>> {
    entity.find(context.values, &context.roles).map(ExpressionValue::Entity)
  }
}
