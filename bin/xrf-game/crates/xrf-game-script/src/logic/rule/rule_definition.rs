use xrf_game_definition::{Definition, DefinitionKind};
use xrf_game_expression::Condition;

use crate::function::action::game_action_call::GameActionCall;
use crate::logic::rule::rule_when::RuleWhen;

/// Kind of rule definitions.
#[derive(Clone, Copy, Debug)]
pub struct RuleKind;

impl DefinitionKind for RuleKind {
  const NAME: &'static str = "rule";
}

/// A rule of the world: when something happens and its condition holds, it runs its actions.
#[derive(Debug, Definition)]
#[definition(kind = RuleKind)]
pub struct RuleDefinition {
  /// What it waits for. Without it, the rule runs each time its `if` becomes true, and does not run again while that
  /// stays true. One that is true as the game first has the rule counts.
  pub when: Option<RuleWhen>,
  /// Condition that must hold as the rule runs. Rules run one by one in name order, so it reads what earlier ones did.
  pub r#if: Option<Condition>,
  /// Actions it runs, in order, at least one. Facts they set wake rules on the next tick.
  pub r#do: Vec<GameActionCall>,
  /// Whether it runs its actions once in a game and never again.
  #[field(default = false)]
  pub once: bool,
}
