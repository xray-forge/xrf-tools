use crate::condition::condition_test::ConditionTest;
use crate::names::expression_function::ExpressionFunction;
use crate::names::expression_functions::ExpressionFunctions;
use crate::names::expression_scope::ExpressionScope;
use crate::names::expression_type::ExpressionType;
use crate::operand::condition_operand::ConditionOperand;
use crate::operand::condition_value::ConditionValue;
use crate::operand::expression_object::ExpressionObject;
use crate::operand::expression_read::ExpressionRead;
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

  /// Finds the value that `name` reads.
  ///
  /// # Errors
  ///
  /// Returns that it reads nothing here, with what to write where that is known.
  pub(crate) fn bind_name(&self, name: ExpressionToken<'_>) -> Result<ConditionOperand, ExpressionError> {
    ExpressionRead::read(name.text, self.scope)
      .map(ConditionOperand::Read)
      .map_err(|problem| self.refuse(name.start, problem))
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
      object: argument,
    } = functions
      .find(name.text)
      .map_err(|problem| vec![self.refuse(name.start, problem)])?;
    let mut problems: Vec<ExpressionError> = Vec::new();
    let mut object: Option<ExpressionObject> = None;
    let mut parameters: &[ExpressionToken<'_>] = arguments;

    if argument.is_given(arguments.len()) {
      let Some((first, rest)) = arguments.split_first() else {
        return Err(vec![self.refuse(
          end,
          format!(
            "'{}' is asked of an object: {}",
            name.text,
            ExpressionObject::describe_all(self.scope)
          ),
        )]);
      };

      parameters = rest;

      match ExpressionObject::read(first.text, self.scope) {
        Ok(bound) => object = Some(bound),
        Err(problem) => problems.push(self.refuse(first.start, problem)),
      }
    }

    // A call tells by its arguments what to watch, so a value that changes cannot stand among them. A parameter keeps
    // its value.
    let read: Vec<ExpressionError> = parameters
      .iter()
      .filter(|argument| ExpressionRead::is_read(argument.text) && self.scope.find_parameter(argument.text).is_none())
      .map(|argument| {
        self.refuse(
          argument.start,
          format!(
            "'{}' is read while the game plays, and '{}' takes a name or a number here",
            argument.text, name.text
          ),
        )
      })
      .collect();

    if !read.is_empty() {
      problems.extend(read);

      return Err(problems);
    }

    let texts: Vec<&str> = parameters.iter().map(|argument| argument.text).collect();

    match functions.bind(name.text, &texts, self.scope) {
      Ok(call) if problems.is_empty() => Ok(ConditionOperand::Call { call, object, r#type }),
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
    let r#type: ExpressionType = operand.get_type();

    if r#type == ExpressionType::Text {
      return Err(self.refuse(
        name.start,
        format!("'{}' is a text, which only a script reads", name.text),
      ));
    }

    let Some(ExpressionComparison { operator, value }) = comparison else {
      let problem: String = match r#type {
        ExpressionType::Boolean => return Ok(ConditionTest::IsTrue(operand)),
        ExpressionType::Integer => format!("'{0}' is an integer: compare it, as in '{0} > 0'", name.text),
        ExpressionType::Number => format!("'{0}' is a number: compare it, as in '{0} > 0.5'", name.text),
        _ => format!("'{0}' is no boolean: compare it, as in '{0} != none'", name.text),
      };

      return Err(self.refuse(name.start, problem));
    };

    // A definition may be named as the player is, and nothing compares a definition with an object.
    let is_name: bool = r#type == ExpressionType::Definition && value.text == ExpressionObject::ACTOR;
    let is_read: bool = !is_name && ExpressionRead::is_read(value.text);

    if r#type == ExpressionType::Boolean && !is_read {
      return Err(self.refuse(
        name.start,
        format!("'{0}' is a boolean: write '{0}' or 'not {0}'", name.text),
      ));
    }

    if !r#type.is_number() {
      self.check_equality(name, operator)?;
    }

    let value: ConditionValue = if is_read {
      self.bind_read(&operand, name, value)
    } else {
      self.bind_written(&operand, name, value)
    }?;

    Ok(ConditionTest::Compare {
      operand,
      operator,
      value,
    })
  }

  /// Returns what `value` reads, which `operand`, written as `name`, is compared with.
  fn bind_read(
    &self,
    operand: &ConditionOperand,
    name: ExpressionToken<'_>,
    value: ExpressionToken<'_>,
  ) -> Result<ConditionValue, ExpressionError> {
    let refuse = |problem: String| self.refuse(value.start, problem);
    let read: ExpressionRead = ExpressionRead::read(value.text, self.scope).map_err(refuse)?;
    let (held, other): (ExpressionType, ExpressionType) = (operand.get_type(), read.get_type());

    if held != other && !(held.is_number() && other.is_number()) {
      return Err(refuse(format!(
        "'{}' is {}, and '{}' {}: compare values of one type",
        name.text,
        held.describe(),
        value.text,
        other.describe()
      )));
    }

    if held == ExpressionType::Definition {
      let kind: Option<&str> = match operand {
        ConditionOperand::Read(held) => held.find_kind(self.scope),
        ConditionOperand::Call { .. } => None,
      };
      let is_of_one_kind: bool = kind.is_some() && kind == read.find_kind(self.scope);

      if !is_of_one_kind {
        return Err(refuse(format!(
          "'{}' and '{}' name definitions of different kinds, so they are never the same",
          name.text, value.text
        )));
      }
    }

    Ok(ConditionValue::Read(read))
  }

  /// Returns the `value` written out, which `operand`, written as `name`, is compared with.
  fn bind_written(
    &self,
    operand: &ConditionOperand,
    name: ExpressionToken<'_>,
    value: ExpressionToken<'_>,
  ) -> Result<ConditionValue, ExpressionError> {
    let refuse = |problem: String| self.refuse(value.start, problem);

    match operand.get_type() {
      ExpressionType::Integer => value.text.parse().map(ConditionValue::Integer).map_err(|_| {
        refuse(format!(
          "'{}' takes a whole number from {} to {}, not '{}'",
          name.text,
          i32::MIN,
          i32::MAX,
          value.text
        ))
      }),
      ExpressionType::Number => Self::read_number(value)
        .map(ConditionValue::Number)
        .ok_or_else(|| refuse(format!("'{}' takes a number, not '{}'", name.text, value.text))),
      _ if value.text == Self::NONE => Ok(ConditionValue::None),
      ExpressionType::Object if value.kind == ExpressionTokenKind::Number => Err(refuse(format!(
        "'{}' is an object, whose id belongs to one game: {} or '{}'",
        name.text,
        ExpressionObject::describe_all(self.scope),
        Self::NONE
      ))),
      ExpressionType::Object => match ExpressionObject::read(value.text, self.scope) {
        Ok(object) => Ok(ConditionValue::Read(ExpressionRead::Object(object))),
        Err(problem) => Err(refuse(problem)),
      },
      _ => {
        let kind: Option<&str> = match operand {
          ConditionOperand::Read(read) => read.find_kind(self.scope),
          ConditionOperand::Call { .. } => None,
        };
        let problem: Option<String> = match kind {
          Some(kind) => self.scope.facts.find_definition_problem(kind, value.text),
          None => Some(format!(
            "'{}' names a definition no fact declares: compare it with '{}'",
            name.text,
            Self::NONE
          )),
        };

        match problem {
          Some(problem) => Err(refuse(problem)),
          None => Ok(ConditionValue::Definition(String::from(value.text))),
        }
      }
    }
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
