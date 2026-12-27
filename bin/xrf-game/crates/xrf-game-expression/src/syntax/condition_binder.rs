use crate::condition::condition_test::ConditionTest;
use crate::names::expression_fact::ExpressionFact;
use crate::names::expression_function::ExpressionFunction;
use crate::names::expression_functions::ExpressionFunctions;
use crate::names::expression_scope::ExpressionScope;
use crate::names::expression_type::ExpressionType;
use crate::operand::condition_entity::ConditionEntity;
use crate::operand::condition_operand::ConditionOperand;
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

  /// Finds the fact `name`.
  ///
  /// # Errors
  ///
  /// Returns that nothing declares it, with the closest name when one is close.
  pub(crate) fn bind_fact(&self, name: ExpressionToken<'_>) -> Result<ExpressionFact, ExpressionError> {
    self.scope.facts.find_fact(name.text).ok_or_else(|| {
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
    let ExpressionFunction { r#type, takes_entity } = functions
      .find(name.text)
      .map_err(|problem| vec![self.refuse(name.start, problem)])?;
    let mut problems: Vec<ExpressionError> = Vec::new();
    let mut entity: Option<ConditionEntity> = None;
    let mut parameters: &[ExpressionToken<'_>] = arguments;

    if takes_entity {
      let Some((first, rest)) = arguments.split_first() else {
        return Err(vec![self.refuse(
          end,
          format!("'{}' is asked of an entity: {}", name.text, self.describe_entities()),
        )]);
      };

      parameters = rest;

      match self.bind_entity(*first) {
        Ok(bound) => entity = Some(bound),
        Err(problem) => problems.push(problem),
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
      (ExpressionType::Definition | ExpressionType::Entity, Some(comparison)) => {
        self.bind_name_test(operand, name, comparison)
      }
    }
  }

  /// Returns the test of `operand`, which names a definition or an entity.
  fn bind_name_test(
    &self,
    operand: ConditionOperand,
    name: ExpressionToken<'_>,
    ExpressionComparison { operator, value }: ExpressionComparison<'_>,
  ) -> Result<ConditionTest, ExpressionError> {
    if operator.is_ordering() {
      return Err(self.refuse(
        name.start,
        format!("'{}' has no order: compare it with '==' or '!='", name.text),
      ));
    }

    let problem: Option<String> = match &operand {
      _ if value.text == Self::NONE => None,
      ConditionOperand::Fact(ExpressionFact {
        id,
        r#type: ExpressionType::Definition,
      }) => self.scope.facts.find_definition_problem(*id, value.text),
      _ => Some(format!(
        "'{}' is an object, whose id belongs to one game: compare it with '{}'",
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

  /// Finds the entity that `argument` names.
  fn bind_entity(&self, argument: ExpressionToken<'_>) -> Result<ConditionEntity, ExpressionError> {
    match argument.text {
      ConditionEntity::ACTOR => Ok(ConditionEntity::Actor),
      ConditionEntity::SUBJECT if self.scope.has_subject => Ok(ConditionEntity::Subject),
      ConditionEntity::SUBJECT => Err(self.refuse(
        argument.start,
        format!("this condition has no subject: {}", self.describe_entities()),
      )),
      name => match self.scope.facts.find_fact(name) {
        Some(ExpressionFact {
          id,
          r#type: ExpressionType::Entity,
        }) => Ok(ConditionEntity::Fact(id)),
        Some(_) => Err(self.refuse(
          argument.start,
          format!("the fact '{name}' holds no entity: {}", self.describe_entities()),
        )),
        None => {
          let advice: String = self
            .scope
            .facts
            .find_closest_fact(name)
            .filter(|closest| {
              self
                .scope
                .facts
                .find_fact(closest)
                .is_some_and(|fact| fact.r#type == ExpressionType::Entity)
            })
            .map(|closest| format!("; did you mean '{closest}'?"))
            .unwrap_or_default();

          Err(self.refuse(
            argument.start,
            format!("'{name}' is no entity: {}{advice}", self.describe_entities()),
          ))
        }
      },
    }
  }

  /// Returns the ways to write an entity here, as advice.
  fn describe_entities(&self) -> &'static str {
    if self.scope.has_subject {
      "write 'subject', 'actor' or a fact that holds one"
    } else {
      "write 'actor' or a fact that holds one"
    }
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
