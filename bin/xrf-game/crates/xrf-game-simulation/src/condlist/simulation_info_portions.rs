use xrf_collections::BTreeSet;
use xrf_game_config::{Condlist, CondlistBranch, CondlistCondition};
use xrf_random::RandomStream;

use crate::condlist::simulation_functions::SimulationFunctions;

/// Info portions of the actor that condlists are checked against (`xr_logic.pick_section_from_condlist`), none in a new
/// game.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SimulationInfoPortions {
  pub infos: BTreeSet<String>,
}

impl SimulationInfoPortions {
  /// Returns the result of the first branch of `condlist` whose conditions all hold, or `None` when none does or its
  /// result is empty.
  ///
  /// Unknown condition functions are false. Probabilities (`~50`) share one draw from `random`, as X-Ray draws
  /// `math.random(100)` once. Effects (`%...%`) are not run.
  pub fn pick<'a>(
    &self,
    condlist: &'a Condlist,
    functions: &SimulationFunctions,
    random: &mut RandomStream,
  ) -> Option<&'a str> {
    let mut draw: Option<u64> = None;

    condlist
      .branches
      .iter()
      .find(|branch| self.holds(branch, functions, random, &mut draw))
      .and_then(|branch| branch.result.as_deref())
  }

  fn holds(
    &self,
    branch: &CondlistBranch,
    functions: &SimulationFunctions,
    random: &mut RandomStream,
    draw: &mut Option<u64>,
  ) -> bool {
    branch.conditions.iter().all(|condition| match condition {
      CondlistCondition::InfoPortion { name, required, .. } => self.infos.contains(name) == *required,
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
        let holds: bool = functions
          .find_condition(name)
          .is_some_and(|condition| condition(self, parameters.as_deref().unwrap_or_default()));

        holds == *expected
      }
    })
  }
}
