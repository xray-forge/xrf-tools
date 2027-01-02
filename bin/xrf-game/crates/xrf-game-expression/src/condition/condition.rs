use std::sync::Arc;

use xrf_collections::BTreeSet;

use crate::condition::condition_call::ConditionCall;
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
    let (root, mut terms) = ConditionParser::read(text, scope)?;

    for term in root.list_negated(false) {
      terms[term].is_negated = true;
    }

    Ok(Self {
      text: String::from(text),
      root,
      terms,
    })
  }

  /// Returns whether a condition can read a fact named `name`, which is neither one of its own words nor a number.
  pub fn is_fact_name(name: &str) -> bool {
    ExpressionLexer::is_name(name) && !ExpressionEntity::is_word(name)
  }

  /// Returns the condition as written.
  pub fn get_text(&self) -> &str {
    &self.text
  }

  /// Returns the numbers of the facts it reads, those that hold an entity included.
  pub fn list_facts(&self) -> BTreeSet<u32> {
    let read = self.terms.iter().filter_map(|term| match term.test.get_operand() {
      Some(ConditionOperand::Fact(fact)) => Some(fact.id),
      _ => None,
    });
    let named = self.list_entities().filter_map(|entity| match entity {
      ExpressionEntity::Fact(fact) => Some(*fact),
      _ => None,
    });

    read.chain(named).collect()
  }

  /// Returns the names of the fields it reads, those that hold an entity included.
  pub fn list_fields(&self) -> BTreeSet<&str> {
    let read = self.terms.iter().filter_map(|term| match term.test.get_operand() {
      Some(ConditionOperand::Field(name, _)) => Some(&**name),
      _ => None,
    });
    let named = self.list_entities().filter_map(|entity| match entity {
      ExpressionEntity::Field(name) => Some(&**name),
      _ => None,
    });

    read.chain(named).collect()
  }

  /// Returns the functions it calls, each bound to its arguments.
  pub fn list_calls(&self) -> impl Iterator<Item = ConditionCall<'_>> {
    self.terms.iter().filter_map(|term| match term.test.get_operand() {
      Some(ConditionOperand::Call { call, entity, .. }) => Some(ConditionCall {
        call,
        entity: entity.as_ref(),
      }),
      _ => None,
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
          text: Arc::clone(&term.text),
          value: term.test.read_value(context),
          holds: term.test.holds(context),
          is_negated: term.is_negated,
        })
        .collect(),
    }
  }

  fn list_entities(&self) -> impl Iterator<Item = &ExpressionEntity> {
    self.terms.iter().flat_map(|term| term.test.list_entities())
  }
}

impl PartialEq for Condition {
  /// Compares the texts, which decide the conditions of one game: a bound call cannot be compared.
  fn eq(&self, other: &Self) -> bool {
    self.text == other.text
  }
}
