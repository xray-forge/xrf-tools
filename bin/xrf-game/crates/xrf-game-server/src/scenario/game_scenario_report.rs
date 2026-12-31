use std::fmt::{self, Display, Formatter};

use serde::Serialize;
use xrf_game_state::ScenarioExpectationReport;

use crate::scenario::game_scenario_action_error::GameScenarioActionError;
use crate::scenario::game_scenario_mismatch::GameScenarioMismatch;
use crate::scenario::game_scenario_mismatch_cause::GameScenarioMismatchCause;

/// Result of a scenario.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameScenarioReport {
  pub name: String,
  pub is_passed: bool,
  /// Ticks that the first play reached.
  pub ticks: u32,
  /// Answers to the expectations, in the order written. A game that broke off leaves out those it did not settle.
  pub expectations: Vec<ScenarioExpectationReport>,
  /// Actions that the game refused.
  pub action_errors: Vec<GameScenarioActionError>,
  /// Difference of the second play, which starts from a save of the first tick and is saved and loaded on the way.
  pub mismatch: Option<GameScenarioMismatch>,
  /// Reason the game did not open or broke off.
  pub error: Option<String>,
}

impl GameScenarioReport {
  /// Sets whether the scenario passed, by everything else in the report.
  #[must_use]
  pub(crate) fn judged(mut self) -> Self {
    self.is_passed = self.error.is_none()
      && self.mismatch.is_none()
      && self.action_errors.is_empty()
      && self.expectations.iter().all(|expectation| expectation.is_met);

    self
  }
}

impl Display for GameScenarioReport {
  /// Writes a line with the verdict, then one for each thing that failed.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    let verdict: &str = if self.is_passed { "passed" } else { "failed" };

    write!(formatter, "{verdict} {}: {} ticks", self.name, self.ticks)?;

    if let Some(error) = &self.error {
      write!(formatter, "\n  the game did not open or broke off: {error}")?;
    }

    for GameScenarioActionError {
      step,
      tick,
      action,
      reason,
    } in &self.action_errors
    {
      write!(
        formatter,
        "\n  script.{step} at tick {tick}: '{action}' was refused: {reason}"
      )?;
    }

    for ScenarioExpectationReport {
      name,
      condition,
      tick,
      terms,
      ..
    } in self.expectations.iter().filter(|expectation| !expectation.is_met)
    {
      write!(
        formatter,
        "\n  expect.{name} at tick {tick}: '{condition}': {}",
        terms.join(", ")
      )?;
    }

    if let Some(GameScenarioMismatch {
      tick,
      cause,
      fields,
      error,
    }) = &self.mismatch
    {
      let cause: &str = match cause {
        GameScenarioMismatchCause::Step => "the second play",
        GameScenarioMismatchCause::SaveLoad => "the second play, saved and loaded,",
      };

      match error {
        Some(error) => write!(formatter, "\n  {cause} broke off at tick {tick}: {error}")?,
        None => write!(
          formatter,
          "\n  {cause} differs at tick {tick}, in {}",
          fields.join(", ")
        )?,
      }
    }

    Ok(())
  }
}
