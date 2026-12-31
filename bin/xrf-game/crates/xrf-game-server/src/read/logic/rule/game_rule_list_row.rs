use xrf_game_expression::Condition;
use xrf_game_script::{DeclaredRule, LogicId, RuleId};
use xrf_game_state::GameState;

use crate::read::logic::game_logic_text::GameLogicText;

/// Rule of the world, as `logic rules` shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameRuleListRow {
  pub(crate) name: String,
  /// Trigger that wakes it.
  pub(crate) trigger: String,
  /// Condition as written.
  pub(crate) condition: Option<String>,
  pub(crate) is_once: bool,
  /// Whether it runs once and has run.
  pub(crate) is_spent: bool,
  /// Tick at which it last ran since the game's start or load.
  pub(crate) last_tick: Option<u64>,
}

impl GameRuleListRow {
  /// Reads the rule `id` of `state`, which `rule` declares.
  pub(crate) fn read(state: &GameState, id: RuleId, rule: &DeclaredRule) -> Self {
    Self {
      name: rule.name.clone(),
      trigger: GameLogicText::describe_trigger(&rule.trigger, &state.static_data.facts),
      condition: rule.condition.as_ref().map(Condition::get_text).map(String::from),
      is_once: rule.is_once,
      is_spent: rule.is_once && state.progress.world_rules.has_run(id),
      last_tick: state
        .logic_trace
        .get(LogicId::Rule(id))
        .and_then(|entry| entry.last_fired),
    }
  }

  /// Describes the rule after its name: `when robbed changes, if robbed; once, spent; fired at tick 12`.
  pub(crate) fn describe(&self) -> String {
    let mut text: String = self.trigger.clone();

    if let Some(condition) = &self.condition {
      text.push_str(&format!(", if {condition}"));
    }

    match (self.is_once, self.is_spent) {
      (true, true) => text.push_str("; once, spent"),
      (true, false) => text.push_str("; once"),
      (false, _) => {}
    }

    if let Some(tick) = self.last_tick {
      text.push_str(&format!("; fired at tick {tick}"));
    }

    text
  }
}
