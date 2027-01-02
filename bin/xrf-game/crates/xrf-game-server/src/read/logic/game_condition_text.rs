use xrf_game_expression::{Condition, ConditionTermReport, ExpressionContext, ExpressionFields};
use xrf_game_loop::LoopStepper;
use xrf_game_script::FailedCondition;
use xrf_game_state::GameState;
use xrf_random::RandomAddress;

use crate::read::logic::game_logic_text::GameLogicText;

/// Parts of a condition that keep a rule or a transition from running, as tools show them.
pub(crate) struct GameConditionText;

impl GameConditionText {
  /// Random domain of the draws of a `chance` a tool shows. The game draws its own when it evaluates the condition.
  const RANDOM_DOMAIN: u64 = RandomAddress::domain("logic.reading");

  /// Returns the terms of `condition` that do not hold now for `fields`, while it does not: `robbed reads false`.
  pub(crate) fn list(
    stepper: &LoopStepper<GameState>,
    condition: &Condition,
    fields: &ExpressionFields,
  ) -> Vec<String> {
    let state: &GameState = stepper.get_state();
    let report = condition.report(&ExpressionContext {
      values: &state.get_query_context(),
      fields: fields.clone(),
      seed: state.world.random.get_seed(),
      address: RandomAddress {
        domain: Self::RANDOM_DOMAIN,
        entity: 0,
        step: stepper.get_time().tick,
        ordinal: 0,
      },
    });

    if report.holds {
      Vec::new()
    } else {
      Self::describe_terms(&report.terms)
    }
  }

  /// Describes `failed`: `did not hold at tick 40, death of 7 zat_guide: subject == actor reads 7 and 0`.
  pub(crate) fn describe(failed: &FailedCondition, state: &GameState) -> String {
    format!(
      "did not hold at tick {}, {}{}: {}",
      failed.tick,
      GameLogicText::describe_cause(&failed.cause, state),
      GameLogicText::describe_fields(&failed.fields, state),
      Self::describe_terms(&failed.terms).join(", ")
    )
  }

  fn describe_terms(terms: &[ConditionTermReport]) -> Vec<String> {
    terms
      .iter()
      .filter(|term| term.is_failing())
      .map(|term| format!("{} reads {}", term.describe(), term.value))
      .collect()
  }
}
