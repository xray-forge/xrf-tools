use serde::Serialize;

use crate::read::effects::game_effect_count::GameEffectCount;

/// Counts of the lasting effects on every creature.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameEffectsReport {
  /// Effects on all creatures together, a stacked one once.
  pub(crate) effects: usize,
  /// Creatures under an effect.
  pub(crate) creatures: usize,
  /// Creatures under each effect, the most first and then by name.
  pub(crate) by_effect: Vec<GameEffectCount>,
}

impl GameEffectsReport {
  /// Describes the totals, then one effect per line.
  pub(crate) fn describe(&self) -> Vec<String> {
    let mut lines: Vec<String> = vec![format!("Effects: {}, creatures: {}", self.effects, self.creatures)];

    lines.extend(
      self
        .by_effect
        .iter()
        .map(|GameEffectCount { effect, creatures }| format!("  {effect} on {creatures}")),
    );
    lines
  }
}
