use crate::condition::condition_node::ConditionNode;
use crate::condition::condition_term::ConditionTerm;
use crate::condition::condition_test::ConditionTest;
use crate::names::expression_fact::ExpressionFact;
use crate::names::expression_names::ExpressionNames;
use crate::names::expression_type::ExpressionType;
use crate::syntax::comparison_operator::ComparisonOperator;
use crate::syntax::expression_error::ExpressionError;
use crate::syntax::expression_lexer::ExpressionLexer;
use crate::syntax::expression_token::ExpressionToken;
use crate::syntax::expression_token_kind::ExpressionTokenKind;

/// Parser of a condition by recursive descent, which looks each name up as it is read.
///
/// A name or a value that does not fit is noted and reading continues. A syntax mistake ends it.
pub(crate) struct ConditionParser<'t, 'n> {
  text: &'t str,
  tokens: Vec<ExpressionToken<'t>>,
  /// Index of the next token.
  next: usize,
  /// Number of brackets and `not`s around the next token.
  depth: usize,
  names: &'n dyn ExpressionNames,
  terms: Vec<ConditionTerm>,
  problems: Vec<ExpressionError>,
}

impl<'t, 'n> ConditionParser<'t, 'n> {
  /// Most brackets and `not`s inside each other, so that no text exhausts the stack.
  const MAX_DEPTH: usize = 32;

  /// Value of a fact that names nothing.
  const NONE: &'static str = "none";

  const CHANCE: &'static str = "chance";

  /// Reads `text` into its root and terms.
  ///
  /// # Errors
  ///
  /// Returns every problem found, in the order of the text.
  pub(crate) fn read(
    text: &'t str,
    names: &'n dyn ExpressionNames,
  ) -> Result<(ConditionNode, Vec<ConditionTerm>), Vec<ExpressionError>> {
    let mut parser: Self = Self {
      text,
      tokens: ExpressionLexer::read(text).map_err(|error| vec![error])?,
      next: 0,
      depth: 0,
      names,
      terms: Vec::new(),
      problems: Vec::new(),
    };

    match parser.read_whole() {
      Ok(root) if parser.problems.is_empty() => Ok((root, parser.terms)),
      Ok(_) => Err(parser.problems),
      Err(error) => {
        parser.problems.push(error);

        Err(parser.problems)
      }
    }
  }

  fn read_whole(&mut self) -> Result<ConditionNode, ExpressionError> {
    let root: ConditionNode = self.read_any()?;

    match self.peek() {
      None => Ok(root),
      Some(token) => Err(self.refuse(
        token.start,
        format!(
          "'{}' follows a whole condition: join two with 'and' or 'or'",
          token.text
        ),
      )),
    }
  }

  /// Reads parts joined by `or`.
  fn read_any(&mut self) -> Result<ConditionNode, ExpressionError> {
    let first: ConditionNode = self.read_all()?;
    let mut parts: Vec<ConditionNode> = vec![first];

    while self.take(ExpressionTokenKind::Or).is_some() {
      parts.push(self.read_all()?);
    }

    Ok(Self::join(parts, ConditionNode::Any))
  }

  /// Reads parts joined by `and`.
  fn read_all(&mut self) -> Result<ConditionNode, ExpressionError> {
    let first: ConditionNode = self.read_part()?;
    let mut parts: Vec<ConditionNode> = vec![first];

    while self.take(ExpressionTokenKind::And).is_some() {
      parts.push(self.read_part()?);
    }

    Ok(Self::join(parts, ConditionNode::All))
  }

  /// Reads a bracket, a constant, a call or a fact, with any `not` before it.
  fn read_part(&mut self) -> Result<ConditionNode, ExpressionError> {
    let Some(token) = self.peek() else {
      return Err(self.refuse(self.text.len(), "a condition is missing"));
    };

    self.next += 1;

    match token.kind {
      ExpressionTokenKind::Not => {
        self.enter(token)?;

        let part: ConditionNode = self.read_part()?;

        self.depth -= 1;

        Ok(ConditionNode::Not(Box::new(part)))
      }
      ExpressionTokenKind::OpenBracket => {
        self.enter(token)?;

        let part: ConditionNode = self.read_any()?;

        self.depth -= 1;
        self.close(token)?;

        Ok(part)
      }
      ExpressionTokenKind::True => Ok(ConditionNode::Constant(true)),
      ExpressionTokenKind::False => Ok(ConditionNode::Constant(false)),
      ExpressionTokenKind::Name => match self.take(ExpressionTokenKind::OpenBracket) {
        Some(bracket) => self.read_call(token, bracket),
        None => self.read_fact(token),
      },
      ExpressionTokenKind::Number
      | ExpressionTokenKind::Comparison(_)
      | ExpressionTokenKind::And
      | ExpressionTokenKind::Or
      | ExpressionTokenKind::CloseBracket => {
        Err(self.refuse(token.start, format!("'{}' stands where a condition starts", token.text)))
      }
    }
  }

  /// Reads the call of `name`, whose opening `bracket` is taken.
  fn read_call(
    &mut self,
    name: ExpressionToken<'t>,
    bracket: ExpressionToken<'t>,
  ) -> Result<ConditionNode, ExpressionError> {
    if name.text != Self::CHANCE {
      return Err(self.refuse(
        name.start,
        format!(
          "'{}' is no function: a condition calls only '{}'",
          name.text,
          Self::CHANCE
        ),
      ));
    }

    let share: Option<f64> = self
      .take(ExpressionTokenKind::Number)
      .and_then(|share| share.text.parse().ok())
      .filter(|share| (0.0..=1.0).contains(share));

    let Some(share) = share else {
      return Err(self.refuse(bracket.get_end(), "'chance' takes a number from 0 to 1"));
    };

    let end: usize = self.close(bracket)?;

    Ok(self.add_term(name.start, end, ConditionTest::Chance(share)))
  }

  /// Reads the fact `name` with the comparison after it, if any.
  fn read_fact(&mut self, name: ExpressionToken<'t>) -> Result<ConditionNode, ExpressionError> {
    let comparison: Option<(ComparisonOperator, ExpressionToken<'t>)> = self.read_comparison()?;
    let end: usize = comparison.map_or_else(|| name.get_end(), |(_, value)| value.get_end());

    match self.bind(name, comparison) {
      Ok(test) => Ok(self.add_term(name.start, end, test)),
      Err(problem) => {
        self.problems.push(problem);

        // Never evaluated, as a problem refuses the whole condition.
        Ok(ConditionNode::Constant(false))
      }
    }
  }

  /// Reads an operator and the value after it, or `None` when no operator is next.
  fn read_comparison(&mut self) -> Result<Option<(ComparisonOperator, ExpressionToken<'t>)>, ExpressionError> {
    let Some(ExpressionToken {
      kind: ExpressionTokenKind::Comparison(operator),
      start,
      ..
    }) = self.peek()
    else {
      return Ok(None);
    };

    self.next += 1;

    match self.peek() {
      // No fact is compared with `true` or `false`, which the type of the fact refuses with its own advice.
      Some(value)
        if matches!(
          value.kind,
          ExpressionTokenKind::Name
            | ExpressionTokenKind::Number
            | ExpressionTokenKind::True
            | ExpressionTokenKind::False
        ) =>
      {
        self.next += 1;

        Ok(Some((operator, value)))
      }
      _ => Err(self.refuse(start, "the comparison has no value after it: write a number or a name")),
    }
  }

  /// Returns the test of the fact `name`, compared as `comparison` says.
  ///
  /// # Errors
  ///
  /// Returns the reason when nothing declares the fact or its type does not take the comparison.
  fn bind(
    &self,
    name: ExpressionToken<'t>,
    comparison: Option<(ComparisonOperator, ExpressionToken<'t>)>,
  ) -> Result<ConditionTest, ExpressionError> {
    let Some(ExpressionFact { id: fact, r#type }) = self.names.find_fact(name.text) else {
      let advice: String = self
        .names
        .find_closest_fact(name.text)
        .map(|closest| format!("; did you mean '{closest}'?"))
        .unwrap_or_default();

      return Err(self.refuse(
        name.start,
        format!("no definition declares a fact '{}'{advice}", name.text),
      ));
    };

    match (r#type, comparison) {
      (ExpressionType::Boolean, None) => Ok(ConditionTest::IsTrue { fact }),
      (ExpressionType::Boolean, Some(_)) => Err(self.refuse(
        name.start,
        format!("'{0}' is a boolean: write '{0}' or 'not {0}'", name.text),
      )),
      (ExpressionType::Integer, None) => Err(self.refuse(
        name.start,
        format!("'{0}' is an integer: compare it, as in '{0} > 0'", name.text),
      )),
      (ExpressionType::Definition | ExpressionType::Entity, None) => Err(self.refuse(
        name.start,
        format!("'{0}' is no boolean: compare it, as in '{0} != none'", name.text),
      )),
      (ExpressionType::Integer, Some((operator, value))) => value
        .text
        .parse()
        .map(|value| ConditionTest::CompareInteger { fact, operator, value })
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
      (ExpressionType::Definition | ExpressionType::Entity, Some((operator, value))) => {
        if operator.is_ordering() {
          return Err(self.refuse(
            name.start,
            format!("'{}' has no order: compare it with '==' or '!='", name.text),
          ));
        }

        if value.text != Self::NONE {
          let problem: Option<String> = if r#type == ExpressionType::Entity {
            Some(format!(
              "'{}' is an object, whose id belongs to one game: compare it with '{}'",
              name.text,
              Self::NONE
            ))
          } else {
            self.names.find_definition_problem(fact, value.text)
          };

          if let Some(problem) = problem {
            return Err(self.refuse(value.start, problem));
          }
        }

        Ok(ConditionTest::CompareDefinition {
          fact,
          is_equal: operator == ComparisonOperator::Equal,
          definition: (value.text != Self::NONE).then(|| String::from(value.text)),
        })
      }
    }
  }

  /// Adds the term written from `start` to `end`.
  fn add_term(&mut self, start: usize, end: usize, test: ConditionTest) -> ConditionNode {
    self.terms.push(ConditionTerm {
      text: String::from(&self.text[start..end]),
      test,
    });

    ConditionNode::Term(self.terms.len() - 1)
  }

  /// Goes one level deeper, into the bracket or `not` of `token`.
  fn enter(&mut self, token: ExpressionToken<'t>) -> Result<(), ExpressionError> {
    self.depth += 1;

    if self.depth > Self::MAX_DEPTH {
      return Err(self.refuse(
        token.start,
        format!(
          "more than {} brackets and 'not's stand inside each other",
          Self::MAX_DEPTH
        ),
      ));
    }

    Ok(())
  }

  /// Takes the bracket that closes `open` and returns the byte offset after it.
  fn close(&mut self, open: ExpressionToken<'t>) -> Result<usize, ExpressionError> {
    match self.take(ExpressionTokenKind::CloseBracket) {
      Some(bracket) => Ok(bracket.get_end()),
      None => Err(self.refuse(
        open.start,
        "this bracket is never closed, or something in it is not joined",
      )),
    }
  }

  /// Takes the next token when it is of `kind`.
  fn take(&mut self, kind: ExpressionTokenKind) -> Option<ExpressionToken<'t>> {
    let token: ExpressionToken<'t> = self.peek().filter(|token| token.kind == kind)?;

    self.next += 1;

    Some(token)
  }

  fn peek(&self) -> Option<ExpressionToken<'t>> {
    self.tokens.get(self.next).copied()
  }

  fn refuse(&self, offset: usize, message: impl Into<String>) -> ExpressionError {
    ExpressionError::new(self.text, offset, message)
  }

  /// Returns the only part of `parts`, or all of them joined.
  fn join(mut parts: Vec<ConditionNode>, join: fn(Vec<ConditionNode>) -> ConditionNode) -> ConditionNode {
    if parts.len() == 1 { parts.remove(0) } else { join(parts) }
  }
}
