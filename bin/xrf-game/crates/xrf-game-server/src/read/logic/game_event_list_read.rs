use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::{LoopStepper, LoopTime};
use xrf_game_script::{DeclaredEvent, EventId};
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

  /// Describes `event`, emitted and told after the seconds `waiting`: `told  emitted by actions and scripts, fields
  /// 'subject' (entity); 2 to be told, the next in 4.5 s`.
  fn describe_event(event: &DeclaredEvent, is_waited: bool, waiting: &[f64], width: usize) -> String {
    let origin: &str = if event.native.is_some() {
      "the game's own"
    } else {
      "emitted by actions and scripts"
    };
    let waited: &str = if is_waited { "" } else { "; nothing waits for it" };

    let emitted: String = match waiting.iter().copied().reduce(f64::min) {
      Some(next) => format!("; {} to be told, the next in {next:.1} s", waiting.len()),
      None => String::new(),
    };

    format!(
      "{:width$}  {origin}, fields {}{waited}{emitted}",
      event.name,
      event.describe_fields()
    )
  }

  /// Returns the seconds after which each emitted event `event` is told, in the order emitted.
  fn list_waiting(stepper: &LoopStepper<GameState>, event: EventId) -> Vec<f64> {
    let LoopTime { tick, step } = *stepper.get_time();

    stepper
      .get_state()
      .progress
      .emitted_events
      .iter()
      .filter(|emitted| emitted.event == event)
      .map(|emitted| emitted.find_end(step).saturating_sub(tick) as f64 * step.as_secs_f64())
      .collect()
  }
}

impl GameRead for GameEventListRead {
  type Report = Vec<String>;

  fn read(self, stepper: &LoopStepper<GameState>) -> Vec<String> {
    let state: &GameState = stepper.get_state();
    let text: &str = self.text.as_deref().unwrap_or_default();
    let asked: Vec<(EventId, &DeclaredEvent, bool)> = state
      .static_data
      .events
      .iter()
      .filter(|(_, event)| event.name.contains(text))
      .map(|(id, event)| {
        let is_waited: bool = state.static_data.get_logic().waits_for(id) || state.hooks.scripts.handles(&event.name);

        (id, event, is_waited)
      })
      .collect();
    let width: usize = asked
      .iter()
      .take(Self::MAX_ROWS)
      .map(|(_, event, _)| event.name.len())
      .max()
      .unwrap_or_default();
    let mut lines: Vec<String> = asked
      .iter()
      .take(Self::MAX_ROWS)
      .map(|(id, event, is_waited)| Self::describe_event(event, *is_waited, &Self::list_waiting(stepper, *id), width))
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
