use xrf_game_console::ConsoleAnswer;
use xrf_game_facts::{FactDefinitions, WorldFacts};
use xrf_game_loop::LoopStepper;
use xrf_game_state::GameState;

use crate::read::facts::game_fact_list_report::GameFactListReport;
use crate::read::facts::game_fact_list_row::GameFactListRow;
use crate::read::game_read::GameRead;

/// Read of `facts list`: the facts whose names contain `text`, or without it those the game has set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameFactListRead {
  pub(crate) text: Option<String>,
}

impl GameFactListRead {
  /// Maximum number of rows.
  pub(crate) const MAX_ROWS: usize = 50;
}

impl GameRead for GameFactListRead {
  type Report = GameFactListReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameFactListReport {
    let state: &GameState = stepper.get_state();
    let definitions: &FactDefinitions = &state.static_data.facts;
    let facts: &WorldFacts = &state.progress.facts;
    let mut asked = definitions
      .iter()
      .map(|(fact, declared)| (declared, facts.get_stored(fact)))
      .filter(|(declared, stored)| match &self.text {
        Some(text) => declared.name.contains(text.as_str()),
        None => stored.is_some(),
      });
    let rows: Vec<GameFactListRow> = asked
      .by_ref()
      .take(Self::MAX_ROWS)
      .map(|(declared, stored)| GameFactListRow {
        name: declared.name.clone(),
        value: stored.unwrap_or(&declared.default).to_string(),
        default: stored.map(|_| declared.default.to_string()),
      })
      .collect();

    GameFactListReport {
      rows,
      more: asked.count(),
      declared: definitions.len(),
    }
  }

  fn describe(report: GameFactListReport) -> ConsoleAnswer {
    ConsoleAnswer::succeed(report.describe())
  }
}
