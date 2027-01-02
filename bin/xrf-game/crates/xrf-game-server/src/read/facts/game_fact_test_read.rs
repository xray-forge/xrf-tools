use xrf_game_console::ConsoleAnswer;
use xrf_game_expression::{
  Condition, ConditionReport, ExpressionContext, ExpressionError, ExpressionFields, ExpressionScope,
};
use xrf_game_facts::FactDefinitions;
use xrf_game_loop::LoopStepper;
use xrf_game_script::GameExpressionFunctions;
use xrf_game_state::GameState;
use xrf_random::RandomAddress;

use crate::read::game_read::GameRead;

/// Read of `facts test`: whether the condition `condition` holds, with each term's value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameFactTestRead {
  pub(crate) condition: String,
}

impl GameFactTestRead {
  /// Random domain of a tested `chance`, which draws once a tick.
  const DOMAIN: u64 = RandomAddress::domain("facts.test");
}

impl GameRead for GameFactTestRead {
  type Report = Result<ConditionReport, Vec<ExpressionError>>;

  fn read(self, stepper: &LoopStepper<GameState>) -> Self::Report {
    let state: &GameState = stepper.get_state();
    let definitions: &FactDefinitions = &state.static_data.facts;

    let scope: ExpressionScope<'_> = ExpressionScope {
      facts: definitions,
      functions: Some(&GameExpressionFunctions::new(definitions.get_definition_names())),
      events: Some(&*state.static_data.events),
      fields: &[],
      has_subject: false,
      objects: None,
    };

    Ok(Condition::read(&self.condition, scope)?.report(&ExpressionContext {
      values: &state.get_query_context(),
      fields: ExpressionFields::default(),
      seed: state.world.random.get_seed(),
      address: RandomAddress {
        domain: Self::DOMAIN,
        entity: 0,
        step: stepper.get_time().tick,
        ordinal: 0,
      },
    }))
  }

  fn describe(report: Self::Report) -> ConsoleAnswer {
    let ConditionReport { holds, terms } = match report {
      Ok(report) => report,
      Err(errors) => {
        let problems: Vec<String> = errors.iter().map(ToString::to_string).collect();

        return ConsoleAnswer::fail(format!("Not a condition: {}", problems.join("; ")));
      }
    };
    let width: usize = terms
      .iter()
      .map(|term| term.describe().chars().count())
      .max()
      .unwrap_or_default();
    let mut lines: Vec<String> = vec![String::from(if holds { "Holds" } else { "Does not hold" })];

    lines.extend(terms.iter().map(|term| {
      format!(
        "{:width$}  {}, reads {}",
        term.describe(),
        !term.is_failing(),
        term.value
      )
    }));

    ConsoleAnswer::succeed(lines)
  }
}
