use std::time::Duration;

use serde::Serialize;
use xrf_game_expression::{Condition, ExpressionContext, ExpressionRoles};
use xrf_game_loop::LoopStepper;
use xrf_game_script::{
  DeclaredStateMachine, DeclaredTransition, GameActionCall, StateMachineId, StateMachineInstance, TransitionTrigger,
};
use xrf_game_state::GameState;
use xrf_random::RandomAddress;

use crate::read::logic::game_logic_text::GameLogicText;
use crate::read::logic::state_machine::game_state_machine_list_row::GameStateMachineListRow;
use crate::read::logic::state_machine::game_state_reading::GameStateReading;
use crate::read::logic::state_machine::game_transition_reading::GameTransitionReading;

/// One state machine as a graph, with where it stands in it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameStateMachineReading {
  #[serde(flatten)]
  pub row: GameStateMachineListRow,
  /// State it starts in.
  pub initial: String,
  /// Whether it starts with the game.
  pub is_autostart: bool,
  /// States, by name.
  pub states: Vec<GameStateReading>,
  /// Transitions, those of each state in the order they are judged, then those out of every state.
  pub transitions: Vec<GameTransitionReading>,
  /// State machines whose state it asks for.
  pub reads: Vec<String>,
  /// State machines it starts.
  pub starts: Vec<String>,
}

impl GameStateMachineReading {
  /// Random domain of the draws of a `chance` a tool shows. The game draws its own when it judges the transition.
  const RANDOM_DOMAIN: u64 = RandomAddress::domain("logic.reading");

  /// Reads the state machine `id`, which `declared` declares.
  pub(crate) fn read(stepper: &LoopStepper<GameState>, id: StateMachineId, declared: &DeclaredStateMachine) -> Self {
    let row: GameStateMachineListRow = Self::read_row(stepper, id, declared);
    let list_texts =
      |actions: &[GameActionCall]| actions.iter().map(|action| String::from(action.get_text())).collect();
    let transitions: Vec<GameTransitionReading> = declared
      .transitions
      .iter()
      .map(|transition| {
        let is_waiting: bool = !row.is_finished && row.state.as_deref().is_some_and(|state| transition.leaves(state));

        GameTransitionReading {
          from: transition.from.clone(),
          to: transition.to.clone(),
          waits: GameLogicText::describe_wait(transition),
          condition: transition.condition.as_ref().map(Condition::get_text).map(String::from),
          actions: list_texts(&transition.actions),
          is_waiting,
          due_in_s: row
            .in_state_s
            .filter(|_| is_waiting)
            .and_then(|time| Self::find_due(transition.trigger, time)),
          failing: if is_waiting {
            Self::list_failing(stepper, transition)
          } else {
            Vec::new()
          },
        }
      })
      .collect();

    Self {
      initial: declared.initial.clone(),
      is_autostart: declared.is_autostart,
      states: declared
        .states
        .iter()
        .map(|state| GameStateReading {
          name: state.name.clone(),
          is_final: state.is_final,
          is_current: row.state.as_ref() == Some(&state.name),
          enter: list_texts(&state.enter),
        })
        .collect(),
      transitions,
      reads: declared.list_read().into_iter().map(String::from).collect(),
      starts: declared.list_started().map(String::from).collect(),
      row,
    }
  }

  /// Reads where the state machine `id` stands, which `declared` declares.
  pub(crate) fn read_row(
    stepper: &LoopStepper<GameState>,
    id: StateMachineId,
    declared: &DeclaredStateMachine,
  ) -> GameStateMachineListRow {
    let instance: Option<&StateMachineInstance> = stepper.get_state().progress.state_machines.get(id);

    GameStateMachineListRow {
      name: declared.name.clone(),
      state: instance.map(|instance| instance.state.clone()),
      is_finished: instance
        .and_then(|instance| declared.find_state(&instance.state))
        .is_some_and(|state| state.is_final),
      in_state_s: instance.map(|instance| {
        let ticks: u64 = stepper.get_time().tick.saturating_sub(instance.entered);

        ticks as f64 * stepper.get_time().step.as_secs_f64()
      }),
    }
  }

  /// Describes the state machine: where it stands, each state with its actions, and each transition, those it waits for
  /// marked `>`.
  pub(crate) fn describe(&self) -> Vec<String> {
    let mut lines: Vec<String> = vec![format!("{}: {}", self.row.name, self.row.describe())];

    for (label, names) in [("reads", &self.reads), ("starts", &self.starts)] {
      if !names.is_empty() {
        lines.push(format!("{label} {}", names.join(", ")));
      }
    }

    for state in &self.states {
      let kind: &str = match (state.is_final, state.name == self.initial) {
        (true, _) => " (final)",
        (false, true) => " (initial)",
        (false, false) => "",
      };

      lines.push(format!("state {}{kind}", state.name));
      lines.extend(state.enter.iter().map(|action| format!("    do {action}")));
    }

    for transition in &self.transitions {
      let mark: &str = if transition.is_waiting { ">" } else { " " };

      lines.push(format!("{mark} {}", transition.describe()));
      lines.extend(transition.actions.iter().map(|action| format!("    do {action}")));
    }

    lines
  }

  /// Returns the seconds until `trigger` is next judged by the clock after `in_state` seconds in the state.
  fn find_due(trigger: TransitionTrigger, in_state: f64) -> Option<f64> {
    let left = |time: Duration| time.as_secs_f64() - in_state;

    match trigger {
      TransitionTrigger::After(time) => Some(left(time)).filter(|left| *left > 0.0),
      TransitionTrigger::Interval(time) => Some(left(time).rem_euclid(time.as_secs_f64())),
      TransitionTrigger::Condition | TransitionTrigger::Event(_) => None,
    }
  }

  /// Returns the terms of the condition of `transition` that do not hold now while it does not: `robbed reads false`.
  fn list_failing(stepper: &LoopStepper<GameState>, transition: &DeclaredTransition) -> Vec<String> {
    let Some(condition) = &transition.condition else {
      return Vec::new();
    };

    if matches!(transition.trigger, TransitionTrigger::Event(_)) {
      return Vec::new();
    }

    let state: &GameState = stepper.get_state();
    let report = condition.report(&ExpressionContext {
      values: &state.get_query_context(),
      roles: ExpressionRoles::default(),
      seed: state.world.random.get_seed(),
      address: RandomAddress {
        domain: Self::RANDOM_DOMAIN,
        entity: 0,
        step: stepper.get_time().tick,
        ordinal: 0,
      },
    });

    if report.holds {
      return Vec::new();
    }

    report
      .terms
      .into_iter()
      .filter(|term| !term.holds)
      .map(|term| format!("{} reads {}", term.text, term.value))
      .collect()
  }
}
