use xrf_game_console::ConsoleAnswer;
use xrf_game_expression::ExpressionFields;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::ObjectId;
use xrf_game_script::{LogicFiring, LogicSource};
use xrf_game_state::GameState;

use crate::read::game_read::GameRead;
use crate::read::logic::game_logic_text::GameLogicText;

/// Read of `logic trace`: the latest firings of the rules and state machines whose names contain `text`, or of every
/// one without it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameLogicTraceRead {
  pub(crate) text: Option<String>,
}

impl GameLogicTraceRead {
  /// Maximum number of firings.
  pub(crate) const MAX_FIRINGS: usize = 20;

  /// Returns the name of the rule or state machine `source`.
  fn find_name<'s>(state: &'s GameState, source: &LogicSource) -> Option<&'s str> {
    source.find_name(&state.static_data.world_rules, &state.static_data.state_machines)
  }

  /// Describes `firing` of `name`: what woke it, then a line for each term of its condition and each action.
  fn describe_firing(state: &GameState, name: &str, firing: &LogicFiring) -> Vec<String> {
    let (subject, moved): (Option<ObjectId>, String) = match &firing.source {
      LogicSource::Rule(_) => (None, String::new()),
      LogicSource::StateMachine { id, from, to } => (
        id.subject,
        match from {
          Some(from) => format!(" {from} -> {to}"),
          None => format!(" starts in {to}"),
        },
      ),
      LogicSource::Objective { id, state, objective } => (id.subject, format!(" {state}: {objective} is done")),
    };
    // Its own subject stands with the name, and an event that has one is about the same.
    let fields: ExpressionFields = match subject {
      Some(_) => firing.fields.without_subject(),
      None => firing.fields.clone(),
    };
    let head: String = format!(
      "Tick {}: {name}{}{moved}, {}{}",
      firing.tick,
      GameLogicText::describe_subject(subject, state),
      GameLogicText::describe_cause(&firing.cause, state),
      GameLogicText::describe_fields(&fields, state)
    );
    let terms = firing
      .terms
      .iter()
      .map(|term| format!("  if {}: {}, reads {}", term.describe(), !term.is_failing(), term.value));
    let actions = firing.actions.iter().map(|action| {
      let outcome: String = match &action.error {
        None => String::from("done"),
        Some(error) => format!("not done, {error}"),
      };

      format!("  do {}: {outcome}", action.text)
    });

    [head].into_iter().chain(terms).chain(actions).collect()
  }
}

impl GameRead for GameLogicTraceRead {
  type Report = Vec<String>;

  fn read(self, stepper: &LoopStepper<GameState>) -> Vec<String> {
    let state: &GameState = stepper.get_state();
    let text: &str = self.text.as_deref().unwrap_or_default();

    state
      .logic_trace
      .iter()
      .filter_map(|firing| Some((Self::find_name(state, &firing.source)?, firing)))
      .filter(|(name, _)| name.contains(text))
      .take(Self::MAX_FIRINGS)
      .flat_map(|(name, firing)| Self::describe_firing(state, name, firing))
      .collect()
  }

  fn describe(report: Vec<String>) -> ConsoleAnswer {
    ConsoleAnswer::succeed(if report.is_empty() {
      vec![String::from("No such rule or state machine has fired lately")]
    } else {
      report
    })
  }
}
