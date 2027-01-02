use crate::condition::condition_term_value::ConditionTermValue;
use crate::operand::condition_operand::ConditionOperand;
use crate::operand::condition_value::ConditionValue;
use crate::operand::expression_object::ExpressionObject;
use crate::operand::expression_read::ExpressionRead;
use crate::syntax::comparison_operator::ComparisonOperator;
use crate::values::expression_context::ExpressionContext;
use crate::values::expression_value::ExpressionValue;

/// Test of a term.
#[derive(Clone, Debug)]
pub(crate) enum ConditionTest {
  /// Boolean that is true.
  IsTrue(ConditionOperand),
  /// Value compared with another. A number that is missing satisfies no comparison. A definition or an object that is
  /// missing equals the word `none` alone, so two missing ones are not the same.
  Compare {
    operand: ConditionOperand,
    operator: ComparisonOperator,
    value: ConditionValue,
  },
  /// Draw below this share.
  Chance(f64),
}

impl ConditionTest {
  /// Returns what the test asks about, or `None` for a draw.
  pub(crate) fn get_operand(&self) -> Option<&ConditionOperand> {
    match self {
      Self::IsTrue(operand) | Self::Compare { operand, .. } => Some(operand),
      Self::Chance(_) => None,
    }
  }

  /// Returns the value that it compares and reads too, if it does.
  fn get_compared(&self) -> Option<&ExpressionRead> {
    match self {
      Self::Compare { value, .. } => value.get_read(),
      _ => None,
    }
  }

  /// Returns the objects it names.
  pub(crate) fn list_objects(&self) -> impl Iterator<Item = &ExpressionObject> {
    let asked: Option<&ExpressionObject> = self.get_operand().and_then(ConditionOperand::get_object);
    let compared: Option<&ExpressionObject> = self.get_compared().and_then(ExpressionRead::get_object);

    asked.into_iter().chain(compared)
  }

  /// Returns the fields of the event it reads.
  pub(crate) fn list_fields(&self) -> impl Iterator<Item = &str> {
    let asked: Option<&str> = self.get_operand().and_then(ConditionOperand::get_field);
    let compared: Option<&str> = self.get_compared().and_then(ExpressionRead::get_field);

    asked.into_iter().chain(compared)
  }

  /// Returns whether it reads what a quest was started with.
  pub(crate) fn reads_parameter(&self) -> bool {
    self.get_operand().is_some_and(ConditionOperand::is_parameter)
      || self.get_compared().is_some_and(ExpressionRead::is_parameter)
  }

  /// Returns the numbers of the facts it reads.
  pub(crate) fn list_facts(&self) -> impl Iterator<Item = u32> {
    let asked: Option<u32> = self.get_operand().and_then(ConditionOperand::get_fact);
    let compared: Option<u32> = self.get_compared().and_then(ExpressionRead::get_fact);

    asked.into_iter().chain(compared)
  }

  /// Returns the objects it compares by the names they have in the world, which nothing tells to have come or gone.
  pub(crate) fn list_compared_names(&self) -> impl Iterator<Item = &str> {
    let asked: Option<&ExpressionObject> = match self {
      Self::Compare {
        operand: ConditionOperand::Read(read),
        ..
      } => read.get_object(),
      _ => None,
    };
    let compared: Option<&ExpressionObject> = self.get_compared().and_then(ExpressionRead::get_object);

    asked.into_iter().chain(compared).filter_map(ExpressionObject::get_name)
  }

  /// Returns whether the test holds.
  pub(crate) fn holds(&self, context: &ExpressionContext<'_>) -> bool {
    match self {
      Self::IsTrue(operand) => operand.read(context) == Some(ExpressionValue::Boolean(true)),
      Self::Compare {
        operand,
        operator,
        value,
      } => {
        let held: Option<ExpressionValue<'_>> = operand.read(context);
        let other: Option<ExpressionValue<'_>> = value.read(context);

        if operand.get_type().is_number() {
          return held
            .and_then(ExpressionValue::as_number)
            .zip(other.and_then(ExpressionValue::as_number))
            .and_then(|(held, other)| held.partial_cmp(&other))
            .is_some_and(|order| operator.accepts(order));
        }

        let is_same: bool = match value {
          ConditionValue::None => held.is_none(),
          _ => held.is_some() && held == other,
        };

        is_same == (*operator == ComparisonOperator::Equal)
      }
      Self::Chance(share) => context.draw() < *share,
    }
  }

  /// Returns the value the test reads, with the one it compares it with when it reads that too.
  pub(crate) fn read_value(&self, context: &ExpressionContext<'_>) -> ConditionTermValue {
    let Some(operand) = self.get_operand() else {
      return ConditionTermValue::Draw(context.draw());
    };
    let held: ConditionTermValue = operand.read(context).into();

    match self.get_compared() {
      Some(read) => ConditionTermValue::Pair {
        held: Box::new(held),
        other: Box::new(read.find(context.values, &context.fields).into()),
      },
      None => held,
    }
  }
}
