use std::collections::BTreeSet;

use xrf_game_config::{Condlist, CondlistBranch, CondlistCondition};
use xrf_game_hooks::HookRegistry;
use xrf_random::RandomStream;

use crate::condlist::simulation_functions::SimulationFunctions;

/// The actor's info portions simulation condlists are judged against (`xr_logic.pick_section_from_condlist`), none in a
/// new game. Condition functions (`=name(...)`, `!name(...)`) come from the hook registry (`SimulationFunctions`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SimulationInfoPortions {
  pub infos: BTreeSet<String>,
}

impl SimulationInfoPortions {
  /// Returns the result of `condlist`'s first branch whose conditions all hold; `None` when none holds or it names
  /// nothing. Unregistered condition functions are false. Probabilities (`~50`) share one draw from `random` per pick,
  /// as `math.random(100)` is drawn once; effects (`%...%`) are not run.
  pub fn pick<'a>(&self, condlist: &'a Condlist, hooks: &HookRegistry, random: &mut RandomStream) -> Option<&'a str> {
    let mut draw: Option<u64> = None;

    condlist
      .branches
      .iter()
      .find(|branch| self.holds(branch, hooks, random, &mut draw))
      .and_then(|branch| branch.result.as_deref())
  }

  fn holds(
    &self,
    branch: &CondlistBranch,
    hooks: &HookRegistry,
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
        let holds: bool = SimulationFunctions::find_condition(hooks, name)
          .is_some_and(|condition| condition(self, parameters.as_deref().unwrap_or_default()));

        holds == *expected
      }
    })
  }
}
