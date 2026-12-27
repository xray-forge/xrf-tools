use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_script::RuleDefinitions;
use xrf_game_state::GameState;

use crate::read::game_read::GameRead;
use crate::read::logic::rule::game_rule_reading::GameRuleReading;

/// Read of `logic rule`: the rule `name`, and why it does not run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameRuleRead {
  pub(crate) name: String,
}

impl GameRead for GameRuleRead {
  /// The rule, or the reason there is none of that name.
  type Report = Result<GameRuleReading, String>;

  fn read(self, stepper: &LoopStepper<GameState>) -> Self::Report {
    let definitions: &RuleDefinitions = &stepper.get_state().static_data.world_rules;
    let name: &str = &self.name;

    match definitions.find(name).and_then(|id| Some((id, definitions.get(id)?))) {
      Some((id, rule)) => Ok(GameRuleReading::read(stepper, id, rule)),
      None => Err(match definitions.find_closest(name) {
        Some(closest) => format!("no definition declares a rule '{name}'; did you mean '{closest}'?"),
        None => format!("no definition declares a rule '{name}'"),
      }),
    }
  }

  fn describe(report: Self::Report) -> ConsoleAnswer {
    match report {
      Ok(reading) => ConsoleAnswer::succeed(reading.describe()),
      Err(error) => ConsoleAnswer::fail(error),
    }
  }
}
