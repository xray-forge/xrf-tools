use xrf_collections::BTreeSet;

use crate::condition::condition_node::ConditionNode;
use crate::condition::condition_report::ConditionReport;
use crate::condition::condition_term::ConditionTerm;
use crate::condition::condition_term_report::ConditionTermReport;
use crate::names::expression_scope::ExpressionScope;
use crate::operand::condition_operand::ConditionOperand;
use crate::operand::expression_entity::ExpressionEntity;
use crate::syntax::condition_parser::ConditionParser;
use crate::syntax::expression_error::ExpressionError;
use crate::syntax::expression_lexer::ExpressionLexer;
use crate::values::expression_context::ExpressionContext;

/// Condition read from its text, with every name in it known.
#[derive(Clone, Debug)]
pub struct Condition {
  text: String,
  root: ConditionNode,
  /// Terms in the order written.
  terms: Vec<ConditionTerm>,
}

impl Condition {
  /// Reads `text`, which may name what is in `scope`. Evaluate it only over values of the same game.
  ///
  /// # Errors
  ///
  /// Returns every unknown name, wrong comparison and refused argument, up to the first syntax mistake.
  pub fn read(text: &str, scope: ExpressionScope<'_>) -> Result<Self, Vec<ExpressionError>> {
    let (root, terms) = ConditionParser::read(text, scope)?;

    Ok(Self {
      text: String::from(text),
      root,
      terms,
    })
  }

  /// Returns whether a condition can read a fact named `name`, which is neither one of its own words nor a number.
  pub fn is_fact_name(name: &str) -> bool {
    ExpressionLexer::is_name(name) && !matches!(name, ExpressionEntity::ACTOR | ExpressionEntity::SUBJECT)
  }

  /// Returns the condition as written.
  pub fn get_text(&self) -> &str {
    &self.text
  }

  /// Returns the numbers of the facts it reads, those that hold the entity of a call included.
  pub fn list_facts(&self) -> BTreeSet<u32> {
    self
      .list_operands()
      .filter_map(|operand| match operand {
        ConditionOperand::Fact(fact) => Some(fact.id),
        ConditionOperand::Call {
          entity: Some(ExpressionEntity::Fact(fact)),
          ..
        } => Some(*fact),
        ConditionOperand::Call { .. } => None,
      })
      .collect()
  }

  /// Returns whether it names the entity it is evaluated for.
  pub fn has_subject(&self) -> bool {
    self.list_operands().any(|operand| {
      matches!(
        operand,
        ConditionOperand::Call {
          entity: Some(ExpressionEntity::Subject),
          ..
        }
      )
    })
  }

  /// Returns whether the condition holds.
  pub fn holds(&self, context: &ExpressionContext<'_>) -> bool {
    self.root.holds(&|term| self.terms[term].test.holds(context))
  }

  /// Evaluates every term, also those that do not decide the answer.
  pub fn report(&self, context: &ExpressionContext<'_>) -> ConditionReport {
    ConditionReport {
      holds: self.holds(context),
      terms: self
        .terms
        .iter()
        .map(|term| ConditionTermReport {
          text: term.text.clone(),
          value: term.test.describe_value(context),
          holds: term.test.holds(context),
        })
        .collect(),
    }
  }

  fn list_operands(&self) -> impl Iterator<Item = &ConditionOperand> {
    self.terms.iter().filter_map(|term| term.test.get_operand())
  }
}

impl PartialEq for Condition {
  /// Compares the texts, which decide the conditions of one game: a bound call cannot be compared.
  fn eq(&self, other: &Self) -> bool {
    self.text == other.text
  }
}
