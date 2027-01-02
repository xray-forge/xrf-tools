use std::sync::Arc;

use crate::condition::condition_test::ConditionTest;
use crate::names::expression_fact::ExpressionFact;
use crate::names::expression_function::ExpressionFunction;
use crate::names::expression_functions::ExpressionFunctions;
use crate::names::expression_scope::ExpressionScope;
use crate::names::expression_type::ExpressionType;
use crate::operand::condition_operand::ConditionOperand;
use crate::operand::expression_entity::ExpressionEntity;
use crate::syntax::comparison_operator::ComparisonOperator;
use crate::syntax::expression_comparison::ExpressionComparison;
use crate::syntax::expression_error::ExpressionError;
use crate::syntax::expression_token::ExpressionToken;
use crate::syntax::expression_token_kind::ExpressionTokenKind;

/// Turns the names of a condition's `text` into what they stand for in its scope, checking their types.
#[derive(Clone, Copy)]
pub(crate) struct ConditionBinder<'t, 'n> {
  pub(crate) text: &'t str,
  pub(crate) scope: ExpressionScope<'n>,
}

impl ConditionBinder<'_, '_> {
  /// Value of what names nothing.
  const NONE: &'static str = "none";

  /// Finds the fact, the field or the entity `name`.
  ///
  /// # Errors
  ///
  /// Returns that the entity is not here, or that nothing declares the fact, with the closest name when one is close.
  pub(crate) fn bind_name(&self, name: ExpressionToken<'_>) -> Result<ConditionOperand, ExpressionError> {
    match self.scope.find_field(name.text) {
      Some(r#type) if r#type != ExpressionType::Entity => {
        return Ok(ConditionOperand::Field(Arc::from(name.text), r#type));
      }
      field if field.is_some() || ExpressionEntity::is_word(name.text) => {
        return ExpressionEntity::read(name.text, self.scope)
          .map(ConditionOperand::Entity)
          .map_err(|problem| self.refuse(name.start, problem));
      }
      _ => {}
    }

    if self.scope.facts.is_refused(name.text) {
      return Err(self.refuse(name.start, ExpressionEntity::describe_refused(name.text)));
    }

    let fact: ExpressionFact = self.scope.facts.find_fact(name.text).ok_or_else(|| {
      if let Some(problem) = self.scope.describe_elsewhere(name.text) {
        return self.refuse(name.start, problem);
      }

      let advice: String = self
        .scope
        .facts
        .find_closest_fact(name.text)
        .map(|closest| format!("; did you mean '{closest}'?"))
        .unwrap_or_default();

      self.refuse(
        name.start,
        format!("no definition declares a fact '{}'{advice}", name.text),
      )
    })?;

    Ok(match fact.r#type {
      ExpressionType::Entity => ConditionOperand::Entity(ExpressionEntity::Fact(fact.id)),
      _ => ConditionOperand::Fact(fact),
    })
  }

  /// Binds the function `name` to `arguments`, in brackets of which the closing one is at `end`.
  ///
  /// # Errors
  ///
  /// Returns why the function is not called here, or every argument it does not take.
  pub(crate) fn bind_call(
    &self,
    name: ExpressionToken<'_>,
    arguments: &[ExpressionToken<'_>],
    end: usize,
  ) -> Result<ConditionOperand, Vec<ExpressionError>> {
    let functions: &dyn ExpressionFunctions = self.scope.functions.ok_or_else(|| {
      vec![self.refuse(
        name.start,
        format!("'{}' is not called here: only 'chance' is", name.text),
      )]
    })?;
    let ExpressionFunction {
      r#type,
      entity: argument,
    } = functions
      .find(name.text)
      .map_err(|problem| vec![self.refuse(name.start, problem)])?;
    let mut problems: Vec<ExpressionError> = Vec::new();
    let mut entity: Option<ExpressionEntity> = None;
    let mut parameters: &[ExpressionToken<'_>] = arguments;

    if argument.is_given(arguments.len()) {
      let Some((first, rest)) = arguments.split_first() else {
        return Err(vec![self.refuse(
          end,
          format!(
            "'{}' is asked of an entity: {}",
            name.text,
            ExpressionEntity::describe_all(self.scope)
          ),
        )]);
      };

      parameters = rest;

      match ExpressionEntity::read(first.text, self.scope) {
        Ok(bound) => entity = Some(bound),
        Err(problem) => problems.push(self.refuse(first.start, problem)),
      }
    }

    let texts: Vec<&str> = parameters.iter().map(|argument| argument.text).collect();

    match functions.bind(name.text, &texts) {
      Ok(call) if problems.is_empty() => Ok(ConditionOperand::Call { call, entity, r#type }),
      Ok(_) => Err(problems),
      Err(errors) => {
        problems.extend(errors.into_iter().map(|error| {
          let start: usize = parameters.get(error.argument).map_or(end, |argument| argument.start);

          self.refuse(start, format!("'{}' {}", name.text, error.message))
        }));

        Err(problems)
      }
    }
  }

  /// Returns the test of `operand`, written as `name` and compared as `comparison` says.
  ///
  /// # Errors
  ///
  /// Returns the reason its type does not take the comparison.
  pub(crate) fn bind_test(
    &self,
    operand: ConditionOperand,
    name: ExpressionToken<'_>,
    comparison: Option<ExpressionComparison<'_>>,
  ) -> Result<ConditionTest, ExpressionError> {
    match (operand.get_type(), comparison) {
      (ExpressionType::Boolean, None) => Ok(ConditionTest::IsTrue(operand)),
      (ExpressionType::Boolean, Some(_)) => Err(self.refuse(
        name.start,
        format!("'{0}' is a boolean: write '{0}' or 'not {0}'", name.text),
      )),
      (ExpressionType::Integer, None) => Err(self.refuse(
        name.start,
        format!("'{0}' is an integer: compare it, as in '{0} > 0'", name.text),
      )),
      (ExpressionType::Number, None) => Err(self.refuse(
        name.start,
        format!("'{0}' is a number: compare it, as in '{0} > 0.5'", name.text),
      )),
      (ExpressionType::Text, _) => Err(self.refuse(
        name.start,
        format!("'{}' is a text, which only a script reads", name.text),
      )),
      (ExpressionType::Definition | ExpressionType::Entity, None) => Err(self.refuse(
        name.start,
        format!("'{0}' is no boolean: compare it, as in '{0} != none'", name.text),
      )),
      (ExpressionType::Integer, Some(ExpressionComparison { operator, value })) => value
        .text
        .parse()
        .map(|value| ConditionTest::CompareInteger {
          operand,
          operator,
          value,
        })
        .map_err(|_| {
          self.refuse(
            value.start,
            format!(
              "'{}' takes a whole number from {} to {}, not '{}'",
              name.text,
              i32::MIN,
              i32::MAX,
              value.text
            ),
          )
        }),
      (ExpressionType::Number, Some(ExpressionComparison { operator, value })) => Self::read_number(value)
        .map(|value| ConditionTest::CompareNumber {
          operand,
          operator,
          value,
        })
        .ok_or_else(|| {
          self.refuse(
            value.start,
            format!("'{}' takes a number, not '{}'", name.text, value.text),
          )
        }),
      (ExpressionType::Definition, Some(comparison)) => self.bind_definition_test(operand, name, comparison),
      (ExpressionType::Entity, Some(comparison)) => self.bind_entity_test(operand, name, comparison),
    }
  }

  /// Returns the test of `operand`, which names a definition.
  fn bind_definition_test(
    &self,
    operand: ConditionOperand,
    name: ExpressionToken<'_>,
    ExpressionComparison { operator, value }: ExpressionComparison<'_>,
  ) -> Result<ConditionTest, ExpressionError> {
    self.check_equality(name, operator)?;

    let problem: Option<String> = match &operand {
      _ if value.text == Self::NONE => None,
      ConditionOperand::Fact(fact) => self.scope.facts.find_definition_problem(fact.id, value.text),
      _ => Some(format!(
        "'{}' names a definition no fact declares: compare it with '{}'",
        name.text,
        Self::NONE
      )),
    };

    if let Some(problem) = problem {
      return Err(self.refuse(value.start, problem));
    }

    Ok(ConditionTest::CompareDefinition {
      operand,
      is_equal: operator == ComparisonOperator::Equal,
      definition: (value.text != Self::NONE).then(|| String::from(value.text)),
    })
  }

  /// Returns the test of `operand`, which is an entity.
  fn bind_entity_test(
    &self,
    operand: ConditionOperand,
    name: ExpressionToken<'_>,
    ExpressionComparison { operator, value }: ExpressionComparison<'_>,
  ) -> Result<ConditionTest, ExpressionError> {
    self.check_equality(name, operator)?;

    let other: Option<ExpressionEntity> = match value {
      _ if value.text == Self::NONE => None,
      ExpressionToken {
        kind: ExpressionTokenKind::Number,
        ..
      } => {
        return Err(self.refuse(
          value.start,
          format!(
            "'{}' is an object, whose id belongs to one game: compare it with {}, a fact that holds one or '{}'",
            name.text,
            ExpressionEntity::list_words(self.scope),
            Self::NONE
          ),
        ));
      }
      _ => Some(ExpressionEntity::read(value.text, self.scope).map_err(|problem| self.refuse(value.start, problem))?),
    };

    Ok(ConditionTest::CompareEntity {
      operand,
      is_equal: operator == ComparisonOperator::Equal,
      other,
    })
  }

  /// Checks that `operator` asks no order of `name`, which has none.
  fn check_equality(&self, name: ExpressionToken<'_>, operator: ComparisonOperator) -> Result<(), ExpressionError> {
    if operator.is_ordering() {
      return Err(self.refuse(
        name.start,
        format!("'{}' has no order: compare it with '==' or '!='", name.text),
      ));
    }

    Ok(())
  }

  fn read_number(value: ExpressionToken<'_>) -> Option<f32> {
    // `inf` and `nan` are names here, though they parse.
    (value.kind == ExpressionTokenKind::Number)
      .then(|| value.text.parse::<f32>().ok())
      .flatten()
      .filter(|value| value.is_finite())
  }

  fn refuse(&self, offset: usize, message: impl Into<String>) -> ExpressionError {
    ExpressionError::new(self.text, offset, message)
  }
}
