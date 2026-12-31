use std::sync::Arc;

use xrf_game_expression::{Condition, ExpressionContext, ExpressionRoles};
use xrf_random::RandomAddress;

use crate::scenario::scenario_definition::ScenarioDefinition;
use crate::scenario::scenario_expectation_definition::ScenarioExpectationDefinition;
use crate::scenario::scenario_expectation_report::ScenarioExpectationReport;
use crate::scenario::scenario_timing::ScenarioTiming;
use crate::state::game_state::GameState;

/// Check of a scenario's expectations while its game is played.
#[derive(Debug)]
pub struct ScenarioCheck {
  scenario: Arc<ScenarioDefinition>,
  /// Objects of the scenario by the names its conditions give them.
  roles: ExpressionRoles,
  /// Answer to each expectation, in the order written, once one is settled.
  reports: Vec<Option<ScenarioExpectationReport>>,
}

impl ScenarioCheck {
  /// Random domain of the draws of a `chance` in an expectation, which are no draws of the game's.
  const RANDOM_DOMAIN: u64 = RandomAddress::domain("scenario.expectation");

  /// Creates the check of `scenario`, whose objects are those of `roles`.
  pub fn new(scenario: Arc<ScenarioDefinition>, roles: ExpressionRoles) -> Self {
    Self {
      reports: scenario.expect.iter().map(|_| None).collect(),
      scenario,
      roles,
    }
  }

  /// Asks each expectation that is not settled of `state`, the game at `tick`. Every tick must be observed, in order.
  pub fn observe(&mut self, tick: u32, state: &GameState) {
    for (index, ((name, expectation), report)) in self.scenario.expect.iter().zip(&mut self.reports).enumerate() {
      let ScenarioExpectationDefinition {
        when,
        from,
        tick: last,
        r#if: condition,
      } = expectation;
      let last: u32 = last.unwrap_or(self.scenario.ticks);
      let first: u32 = if *when == ScenarioTiming::At { last } else { *from };

      if report.is_some() || !(first..=last).contains(&tick) {
        continue;
      }

      let context: ExpressionContext<'_> = ExpressionContext {
        values: &state.get_query_context(),
        roles: self.roles.clone(),
        seed: state.world.random.get_seed(),
        address: RandomAddress {
          domain: Self::RANDOM_DOMAIN,
          entity: index as u64,
          step: u64::from(tick),
          ordinal: 0,
        },
      };

      *report = when
        .settle(tick, last, condition.holds(&context))
        .map(|is_met| ScenarioExpectationReport {
          name: name.clone(),
          when: *when,
          condition: String::from(condition.get_text()),
          is_met,
          tick,
          terms: Self::describe_terms(condition, &context),
        });
    }
  }

  /// Returns the answers, in the order the expectations are written. Those that no observed tick settled are left out.
  pub fn into_reports(self) -> Vec<ScenarioExpectationReport> {
    self.reports.into_iter().flatten().collect()
  }

  fn describe_terms(condition: &Condition, context: &ExpressionContext<'_>) -> Vec<String> {
    condition
      .report(context)
      .terms
      .iter()
      .map(|term| format!("{} reads {}", term.text, term.value))
      .collect()
  }
}
