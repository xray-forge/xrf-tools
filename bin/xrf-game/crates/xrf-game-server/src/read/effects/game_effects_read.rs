use std::cmp::Reverse;

use xrf_collections::BTreeMap;
use xrf_game_console::ConsoleAnswer;
use xrf_game_effects::{ActiveEffects, EffectDefinitions};
use xrf_game_loop::LoopStepper;
use xrf_game_state::GameState;
use xrf_game_world::{Online, Store};

use crate::read::effects::game_effect_count::GameEffectCount;
use crate::read::effects::game_effects_report::GameEffectsReport;
use crate::read::game_read::GameRead;

/// Read of the counts of effects on creatures, for `effects status` and the bridge `effects` read.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GameEffectsRead;

impl GameRead for GameEffectsRead {
  type Report = GameEffectsReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameEffectsReport {
    let state: &GameState = stepper.get_state();
    let definitions: &EffectDefinitions = &state.static_data.effects;
    let active: &Store<ActiveEffects, Online> = &state.world.stores.effects;
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();

    // A creature has each effect once at most.
    for held in active.iter().flat_map(|(_, row)| &row.effects) {
      if let Some(name) = definitions.get_name(held.effect) {
        *counts.entry(name).or_default() += 1;
      }
    }

    let mut by_effect: Vec<GameEffectCount> = counts
      .into_iter()
      .map(|(name, creatures)| GameEffectCount {
        effect: String::from(name),
        creatures,
      })
      .collect();

    by_effect.sort_by_key(|count| Reverse(count.creatures));

    GameEffectsReport {
      effects: by_effect.iter().map(|count| count.creatures).sum(),
      creatures: active.iter().filter(|(_, row)| !row.effects.is_empty()).count(),
      by_effect,
    }
  }

  fn describe(report: GameEffectsReport) -> ConsoleAnswer {
    ConsoleAnswer::succeed(report.describe())
  }
}
