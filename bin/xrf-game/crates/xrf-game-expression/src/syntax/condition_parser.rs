use std::sync::Arc;

use crate::condition::condition_node::ConditionNode;
use crate::condition::condition_term::ConditionTerm;
use crate::condition::condition_test::ConditionTest;
use crate::names::expression_scope::ExpressionScope;
use crate::operand::condition_operand::ConditionOperand;
use crate::syntax::condition_binder::ConditionBinder;
use crate::syntax::expression_comparison::ExpressionComparison;
use crate::syntax::expression_error::ExpressionError;
use crate::syntax::expression_lexer::ExpressionLexer;
use crate::syntax::expression_token::ExpressionToken;
use crate::syntax::expression_token_kind::ExpressionTokenKind;

/// Parser of a condition by recursive descent, which binds each name as it is read.
///
/// A name or a value that does not fit is noted and reading continues. A syntax mistake ends it.
pub(crate) struct ConditionParser<'t, 'n> {
  text: &'t str,
  tokens: Vec<ExpressionToken<'t>>,
  /// Index of the next token.
  next: usize,
  /// Number of brackets and `not`s around the next token.
  depth: usize,
  binder: ConditionBinder<'t, 'n>,
  terms: Vec<ConditionTerm>,
  problems: Vec<ExpressionError>,
}

impl<'t, 'n> ConditionParser<'t, 'n> {
  /// Most brackets and `not`s inside each other, so that no text exhausts the stack.
  const MAX_DEPTH: usize = 32;

  const CHANCE: &'static str = "chance";

  /// Reads `text` into its root and terms.
  ///
  /// # Errors
  ///
  /// Returns every problem found, in the order of the text.
  pub(crate) fn read(
    text: &'t str,
    scope: ExpressionScope<'n>,
  ) -> Result<(ConditionNode, Vec<ConditionTerm>), Vec<ExpressionError>> {
    let mut parser: Self = Self {
      text,
      tokens: ExpressionLexer::read(text).map_err(|error| vec![error])?,
      next: 0,
      depth: 0,
      binder: ConditionBinder { text, scope },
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

  /// Reads a bracket, a constant, a call, a fact or an entity, with any `not` before it.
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
        Some(bracket) if token.text == Self::CHANCE => self.read_chance(token, bracket),
        Some(bracket) => self.read_call(token, bracket),
        None => self.read_name(token),
      },
      ExpressionTokenKind::Number
      | ExpressionTokenKind::Comparison(_)
      | ExpressionTokenKind::And
      | ExpressionTokenKind::Or
      | ExpressionTokenKind::CloseBracket
      | ExpressionTokenKind::Comma => {
        Err(self.refuse(token.start, format!("'{}' stands where a condition starts", token.text)))
      }
    }
  }

  /// Reads `chance`, whose opening `bracket` is taken.
  fn read_chance(
    &mut self,
    name: ExpressionToken<'t>,
    bracket: ExpressionToken<'t>,
  ) -> Result<ConditionNode, ExpressionError> {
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

  /// Reads the call of `name`, whose opening `bracket` is taken, with the comparison after it, if any.
  fn read_call(
    &mut self,
    name: ExpressionToken<'t>,
    bracket: ExpressionToken<'t>,
  ) -> Result<ConditionNode, ExpressionError> {
    let arguments: Vec<ExpressionToken<'t>> = self.read_arguments()?;
    let end: usize = self.close(bracket)?;
    let written: ExpressionToken<'t> = ExpressionToken {
      kind: ExpressionTokenKind::Name,
      text: &self.text[name.start..end],
      start: name.start,
    };
    let comparison: Option<ExpressionComparison<'t>> = self.read_comparison()?;
    let operand: Result<ConditionOperand, Vec<ExpressionError>> =
      self.binder.bind_call(name, &arguments, end - bracket.text.len());

    Ok(self.add_test(operand, written, comparison))
  }

  /// Reads the arguments of a call, up to its closing bracket.
  fn read_arguments(&mut self) -> Result<Vec<ExpressionToken<'t>>, ExpressionError> {
    let mut arguments: Vec<ExpressionToken<'t>> = Vec::new();

    if self
      .peek()
      .is_some_and(|token| token.kind == ExpressionTokenKind::CloseBracket)
    {
      return Ok(arguments);
    }

    loop {
      match self.peek() {
        Some(argument) if argument.is_value() => {
          self.next += 1;
          arguments.push(argument);
        }
        Some(other) => {
          return Err(self.refuse(
            other.start,
            format!("'{}' is no argument: write a name or a number", other.text),
          ));
        }
        None => return Err(self.refuse(self.text.len(), "an argument is missing")),
      }

      if self.take(ExpressionTokenKind::Comma).is_none() {
        return Ok(arguments);
      }
    }
  }

  /// Reads the fact or the entity `name` with the comparison after it, if any.
  fn read_name(&mut self, name: ExpressionToken<'t>) -> Result<ConditionNode, ExpressionError> {
    let comparison: Option<ExpressionComparison<'t>> = self.read_comparison()?;
    let operand: Result<ConditionOperand, Vec<ExpressionError>> =
      self.binder.bind_name(name).map_err(|problem| vec![problem]);

    Ok(self.add_test(operand, name, comparison))
  }

  /// Reads an operator and the value after it, or `None` when no operator is next.
  fn read_comparison(&mut self) -> Result<Option<ExpressionComparison<'t>>, ExpressionError> {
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
      // Nothing is compared with `true` or `false`, which the type of the operand refuses with its own advice.
      Some(value) if value.is_value() => {
        self.next += 1;

        Ok(Some(ExpressionComparison { operator, value }))
      }
      _ => Err(self.refuse(start, "the comparison has no value after it: write a number or a name")),
    }
  }

  /// Adds the term that tests `operand`, written as `name`, or notes why it does not.
  fn add_test(
    &mut self,
    operand: Result<ConditionOperand, Vec<ExpressionError>>,
    name: ExpressionToken<'t>,
    comparison: Option<ExpressionComparison<'t>>,
  ) -> ConditionNode {
    let end: usize = comparison.map_or_else(|| name.get_end(), |comparison| comparison.value.get_end());
    let test: Result<ConditionTest, Vec<ExpressionError>> = operand.and_then(|operand| {
      self
        .binder
        .bind_test(operand, name, comparison)
        .map_err(|problem| vec![problem])
    });

    match test {
      Ok(test) => self.add_term(name.start, end, test),
      Err(problems) => {
        self.problems.extend(problems);

        // Never evaluated, as a problem refuses the whole condition.
        ConditionNode::Constant(false)
      }
    }
  }

  /// Adds the term written from `start` to `end`.
  fn add_term(&mut self, start: usize, end: usize, test: ConditionTest) -> ConditionNode {
    self.terms.push(ConditionTerm {
      text: Arc::from(&self.text[start..end]),
      test,
      is_negated: false,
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
