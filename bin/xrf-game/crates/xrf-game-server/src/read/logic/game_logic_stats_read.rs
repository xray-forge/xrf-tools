use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_script::{LogicId, LogicStats, TransitionInstanceId};
use xrf_game_state::GameState;

use crate::read::game_read::GameRead;
use crate::read::logic::game_logic_stats_report::GameLogicStatsReport;
use crate::read::logic::game_logic_text::GameLogicText;

/// Read of `logic stats`: how often the rules and transitions whose names contain `text` were triggered, evaluated and
/// fired, or every one without it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameLogicStatsRead {
  pub(crate) text: Option<String>,
}

impl GameLogicStatsRead {
  /// Maximum number of rows.
  pub(crate) const MAX_ROWS: usize = 20;

  /// Returns the name of `id`: the rule's, or the state machine's with its subject and the states of the transition
  /// or the objective it completes.
  fn find_name(state: &GameState, id: LogicId) -> Option<String> {
    match id {
      LogicId::Rule(rule) => Some(state.static_data.world_rules.get(rule)?.name.clone()),
      LogicId::Transition(TransitionInstanceId {
        transition: number,
        subject,
      }) => {
        let (state_machine, transition) = state.static_data.state_machines.find_transition(number)?;
        let subject: String = GameLogicText::describe_subject(subject, state);

        let from: &str = transition.from.as_deref().unwrap_or("any state");
        let moved: String = match &transition.objective {
          Some(objective) => format!("{from}: {objective}"),
          None => format!("{from} -> {}", transition.to),
        };

        Some(format!(
          "{}{subject} {moved}",
          state.static_data.state_machines.get(state_machine)?.name
        ))
      }
    }
  }
}

impl GameRead for GameLogicStatsRead {
  type Report = GameLogicStatsReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameLogicStatsReport {
    let state: &GameState = stepper.get_state();
    let text: &str = self.text.as_deref().unwrap_or_default();
    let mut rows: Vec<(String, LogicStats)> = state
      .logic_trace
      .iter_entries()
      .filter_map(|(id, entry)| Some((Self::find_name(state, id)?, entry.stats)))
      .filter(|(name, _)| name.contains(text))
      .collect();

    rows.sort_by(|(name, stats), (other, others)| {
      (others.evaluated, others.triggered, name).cmp(&(stats.evaluated, stats.triggered, other))
    });

    let more: usize = rows.len().saturating_sub(Self::MAX_ROWS);

    rows.truncate(Self::MAX_ROWS);

    GameLogicStatsReport {
      total: state.logic_trace.get_stats(),
      rows,
      more,
    }
  }

  fn describe(report: GameLogicStatsReport) -> ConsoleAnswer {
    ConsoleAnswer::succeed(report.describe())
  }
}
