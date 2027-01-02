use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_script::DeclaredEvent;
use xrf_game_state::GameState;

use crate::read::game_read::GameRead;

/// Read of `logic events`: the events whose names contain `text`, or every event without it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameEventListRead {
  pub(crate) text: Option<String>,
}

impl GameEventListRead {
  /// Maximum number of rows.
  pub(crate) const MAX_ROWS: usize = 50;

  /// Describes `event`: `told  emitted by actions and scripts, fields 'subject' (entity); nothing waits for it`.
  fn describe_event(event: &DeclaredEvent, is_waited: bool, width: usize) -> String {
    let origin: &str = if event.native.is_some() {
      "the game's own"
    } else {
      "emitted by actions and scripts"
    };
    let waited: &str = if is_waited { "" } else { "; nothing waits for it" };

    format!(
      "{:width$}  {origin}, fields {}{waited}",
      event.name,
      event.describe_fields()
    )
  }
}

impl GameRead for GameEventListRead {
  type Report = Vec<String>;

  fn read(self, stepper: &LoopStepper<GameState>) -> Vec<String> {
    let state: &GameState = stepper.get_state();
    let text: &str = self.text.as_deref().unwrap_or_default();
    let asked: Vec<(&DeclaredEvent, bool)> = state
      .static_data
      .events
      .iter()
      .filter(|(_, event)| event.name.contains(text))
      .map(|(id, event)| {
        let is_waited: bool = state.static_data.get_logic().waits_for(id) || state.hooks.scripts.handles(&event.name);

        (event, is_waited)
      })
      .collect();
    let width: usize = asked
      .iter()
      .take(Self::MAX_ROWS)
      .map(|(event, _)| event.name.len())
      .max()
      .unwrap_or_default();
    let mut lines: Vec<String> = asked
      .iter()
      .take(Self::MAX_ROWS)
      .map(|(event, is_waited)| Self::describe_event(event, *is_waited, width))
      .collect();

    if asked.len() > Self::MAX_ROWS {
      lines.push(format!("{} more events", asked.len() - Self::MAX_ROWS));
    }

    lines
  }

  fn describe(report: Vec<String>) -> ConsoleAnswer {
    ConsoleAnswer::succeed(if report.is_empty() {
      vec![String::from("No event has such a name")]
    } else {
      report
    })
  }
}
