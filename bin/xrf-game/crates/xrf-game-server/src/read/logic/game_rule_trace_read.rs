use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_script::{DeclaredRule, RuleFiring};
use xrf_game_state::GameState;

use crate::read::game_read::GameRead;
use crate::read::logic::game_rule_text::GameRuleText;

/// Read of `logic trace`: the latest firings of the rules whose names contain `text`, or of every rule without it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameRuleTraceRead {
  pub(crate) text: Option<String>,
}

impl GameRuleTraceRead {
  /// Maximum number of firings.
  pub(crate) const MAX_FIRINGS: usize = 20;

  /// Describes `firing` of `rule`: what woke it, then a line for each term of its condition and each action.
  fn describe_firing(state: &GameState, rule: &DeclaredRule, firing: &RuleFiring) -> Vec<String> {
    let subject: String = firing
      .subject
      .map(|subject| format!(" of {subject}"))
      .unwrap_or_default();
    let head: String = format!(
      "Tick {}: {}, {}{subject}",
      firing.tick,
      rule.name,
      GameRuleText::describe_cause(firing.cause, &state.static_data.facts)
    );
    let terms = firing
      .terms
      .iter()
      .map(|term| format!("  if {}: {}, reads {}", term.text, term.holds, term.value));
    let actions = rule.actions.iter().zip(&firing.taken).map(|(action, is_taken)| {
      let outcome: &str = if *is_taken { "done" } else { "not taken" };

      format!("  do {}: {outcome}", action.get_text())
    });

    [head].into_iter().chain(terms).chain(actions).collect()
  }
}

impl GameRead for GameRuleTraceRead {
  type Report = Vec<String>;

  fn read(self, stepper: &LoopStepper<GameState>) -> Vec<String> {
    let state: &GameState = stepper.get_state();
    let text: &str = self.text.as_deref().unwrap_or_default();

    state
      .rule_trace
      .iter()
      .filter_map(|firing| Some((state.static_data.world_rules.get(firing.rule)?, firing)))
      .filter(|(rule, _)| rule.name.contains(text))
      .take(Self::MAX_FIRINGS)
      .flat_map(|(rule, firing)| Self::describe_firing(state, rule, firing))
      .collect()
  }

  fn describe(report: Vec<String>) -> ConsoleAnswer {
    ConsoleAnswer::succeed(if report.is_empty() {
      vec![String::from("No such rule has fired lately")]
    } else {
      report
    })
  }
}
