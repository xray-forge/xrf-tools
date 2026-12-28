use xrf_game_expression::ExpressionRoles;
use xrf_game_loop::LoopStepper;
use xrf_game_script::{DeclaredRule, LogicId, LogicStats, LogicTraceEntry, RuleId, RuleTrigger};
use xrf_game_state::GameState;

use crate::read::logic::game_condition_text::GameConditionText;
use crate::read::logic::rule::game_rule_list_row::GameRuleListRow;

/// One rule, with what became of it and what keeps it from running.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameRuleReading {
  pub(crate) row: GameRuleListRow,
  /// Actions as written, in the order they run.
  pub(crate) actions: Vec<String>,
  /// Terms of its condition that do not hold now, each with the value it reads; empty for a rule that waits for an
  /// event, whose entities are not known before it.
  pub(crate) failing: Vec<String>,
  /// Whether it waits for its condition to become true anew, which has held since it last ran.
  pub(crate) is_holding: bool,
  pub(crate) stats: LogicStats,
  /// Why it did not fire at the latest event, for one that waits for an event.
  pub(crate) failed: Option<String>,
}

impl GameRuleReading {
  /// Reads the rule `id`, which `rule` declares.
  pub(crate) fn read(stepper: &LoopStepper<GameState>, id: RuleId, rule: &DeclaredRule) -> Self {
    let state: &GameState = stepper.get_state();
    let row: GameRuleListRow = GameRuleListRow::read(state, id, rule);
    let entry: Option<&LogicTraceEntry> = state.logic_trace.get(LogicId::Rule(id));

    Self {
      actions: rule
        .actions
        .iter()
        .map(|action| String::from(action.get_text()))
        .collect(),
      failing: match (&rule.condition, &rule.trigger) {
        (Some(condition), RuleTrigger::Reads(_) | RuleTrigger::Changed(_) | RuleTrigger::Interval(_)) => {
          GameConditionText::list(stepper, condition, &ExpressionRoles::default())
        }
        _ => Vec::new(),
      },
      is_holding: state.progress.world_rules.is_holding(id) && !row.is_spent,
      row,
      stats: entry.map(|entry| entry.stats).unwrap_or_default(),
      failed: entry
        .and_then(|entry| entry.failed.as_ref())
        .map(|failed| GameConditionText::describe(failed, state)),
    }
  }

  /// Describes the rule in a line, then its actions, what it lacks now, how often it ran and its latest failure.
  pub(crate) fn describe(&self) -> Vec<String> {
    let mut lines: Vec<String> = vec![format!("{}: {}", self.row.name, self.row.describe())];

    lines.extend(self.actions.iter().map(|action| format!("  do {action}")));

    if !self.failing.is_empty() {
      lines.push(format!("  now {}", self.failing.join(", ")));
    }

    if self.is_holding {
      lines.push(String::from(
        "  now holds: runs again once its condition has stopped holding and becomes true",
      ));
    }

    lines.push(format!("  {} since the start or load", self.stats));
    lines.extend(self.failed.iter().map(|failed| format!("  {failed}")));

    lines
  }
}
