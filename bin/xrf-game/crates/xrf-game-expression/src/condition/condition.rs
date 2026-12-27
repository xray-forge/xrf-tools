use crate::condition::condition_node::ConditionNode;
use crate::condition::condition_report::ConditionReport;
use crate::condition::condition_term::ConditionTerm;
use crate::condition::condition_term_report::ConditionTermReport;
use crate::names::expression_names::ExpressionNames;
use crate::syntax::condition_parser::ConditionParser;
use crate::syntax::expression_error::ExpressionError;
use crate::syntax::expression_lexer::ExpressionLexer;
use crate::values::expression_context::ExpressionContext;

/// Condition read from its text, with every name in it known.
#[derive(Clone, Debug, PartialEq)]
pub struct Condition {
  root: ConditionNode,
  /// Terms in the order written.
  terms: Vec<ConditionTerm>,
}

impl Condition {
  /// Reads `text` over the facts of `names`. Evaluate it only over values of the same facts.
  ///
  /// # Errors
  ///
  /// Returns every unknown name and wrong comparison, up to the first syntax mistake.
  pub fn read(text: &str, names: &dyn ExpressionNames) -> Result<Self, Vec<ExpressionError>> {
    let (root, terms) = ConditionParser::read(text, names)?;

    Ok(Self { root, terms })
  }

  /// Returns whether a condition can read a fact named `name`, which is neither one of its own words nor a number.
  pub fn is_fact_name(name: &str) -> bool {
    ExpressionLexer::is_name(name)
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
}
