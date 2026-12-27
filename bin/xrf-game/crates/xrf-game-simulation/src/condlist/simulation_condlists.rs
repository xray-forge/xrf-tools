use xrf_game_config::{Condlist, CondlistBranch, CondlistCondition};
use xrf_game_facts::FactValues;
use xrf_random::RandomStream;

use crate::condlist::simulation_functions::SimulationFunctions;

/// What condlists are checked against (`xr_logic.pick_section_from_condlist`): facts, which hold the actor's info
/// portions, and condition functions.
#[derive(Clone, Copy, Debug)]
pub struct SimulationCondlists<'a> {
  pub facts: FactValues<'a>,
  pub functions: &'a SimulationFunctions,
}

impl SimulationCondlists<'_> {
  /// Returns the result of the first branch of `condlist` whose conditions all hold, or `None` when none does or its
  /// result is empty.
  ///
  /// The actor has an info portion while the boolean fact of its name is true. One that nothing declares is never had,
  /// and an unknown condition function is false. Probabilities (`~50`) share one draw from `random`, as X-Ray draws
  /// `math.random(100)` once. Effects (`%...%`) are not run.
  pub fn pick<'c>(&self, condlist: &'c Condlist, random: &mut RandomStream) -> Option<&'c str> {
    let mut draw: Option<u64> = None;

    condlist
      .branches
      .iter()
      .find(|branch| self.holds(branch, random, &mut draw))
      .and_then(|branch| branch.result.as_deref())
  }

  fn holds(&self, branch: &CondlistBranch, random: &mut RandomStream, draw: &mut Option<u64>) -> bool {
    branch.conditions.iter().all(|condition| match condition {
      CondlistCondition::InfoPortion { name, required, .. } => self.facts.is_true(name) == *required,
      CondlistCondition::Probability { value, .. } => {
        let rolled: u64 = *draw.get_or_insert_with(|| random.below(100) + 1);

        *value >= rolled as f64
      }
      CondlistCondition::Function {
        expected,
        name,
        parameters,
        ..
      } => {
        let holds: bool = self
          .functions
          .find_condition(name)
          .is_some_and(|condition| condition(self.facts, parameters.as_deref().unwrap_or_default()));

        holds == *expected
      }
    })
  }
}
