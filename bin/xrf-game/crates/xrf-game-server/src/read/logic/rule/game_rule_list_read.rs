use xrf_game_console::ConsoleAnswer;
use xrf_game_expression::Condition;
use xrf_game_loop::LoopStepper;
use xrf_game_script::RuleDefinitions;
use xrf_game_state::GameState;

use crate::read::game_read::GameRead;
use crate::read::logic::game_logic_text::GameLogicText;
use crate::read::logic::rule::game_rule_list_report::GameRuleListReport;
use crate::read::logic::rule::game_rule_list_row::GameRuleListRow;

/// Read of `logic rules`: the rules whose names contain `text`, or every rule without it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameRuleListRead {
  pub(crate) text: Option<String>,
}

impl GameRuleListRead {
  /// Maximum number of rows.
  pub(crate) const MAX_ROWS: usize = 50;
}

impl GameRead for GameRuleListRead {
  type Report = GameRuleListReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameRuleListReport {
    let state: &GameState = stepper.get_state();
    let definitions: &RuleDefinitions = &state.static_data.world_rules;
    let text: &str = self.text.as_deref().unwrap_or_default();
    let mut asked = definitions.iter().filter(|(_, rule)| rule.name.contains(text));
    let rows: Vec<GameRuleListRow> = asked
      .by_ref()
      .take(Self::MAX_ROWS)
      .map(|(id, rule)| GameRuleListRow {
        name: rule.name.clone(),
        trigger: GameLogicText::describe_trigger(&rule.trigger, &state.static_data.facts),
        condition: rule.condition.as_ref().map(Condition::get_text).map(String::from),
        is_once: rule.is_once,
        is_spent: state.progress.world_rules.is_spent(id),
        last_tick: state.logic_trace.find_last(id).map(|firing| firing.tick),
      })
      .collect();

    GameRuleListReport {
      rows,
      more: asked.count(),
      declared: definitions.len(),
    }
  }

  fn describe(report: GameRuleListReport) -> ConsoleAnswer {
    ConsoleAnswer::succeed(report.describe())
  }
}
