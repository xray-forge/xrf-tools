use serde::Serialize;
use xrf_game_attributes::AttributeRegistry;
use xrf_game_effects::{ActiveEffect, Effect, EffectClock, EffectDefinitions, EffectEnd, EffectTime};

use crate::read::effects::game_effect_source_reading::GameEffectSourceReading;
use crate::read::inspect::game_inspect_modifier::GameInspectModifier;

/// Lasting effect on an inspected creature, with its cause and the time it has left.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectEffect {
  /// Name of its definition.
  pub(crate) effect: String,
  #[serde(flatten)]
  pub(crate) source: GameEffectSourceReading,
  /// Tick it was last put on.
  pub(crate) applied_tick: u64,
  /// Clock its time runs on: `simulation`, the seconds of play, or `game`, the seconds of the world's day; null for one
  /// that lasts until it is removed.
  pub(crate) clock: Option<EffectClock>,
  /// Time left in seconds of that clock; null for one that lasts until it is removed.
  pub(crate) remaining_s: Option<f64>,
  /// Times each modifier counts.
  pub(crate) stacks: u16,
  pub(crate) modifiers: Vec<GameInspectModifier>,
}

impl GameInspectEffect {
  /// Copies `active` with the time it has left at `now`; `None` for an effect of other definitions.
  pub(crate) fn of(
    active: &ActiveEffect,
    effects: &EffectDefinitions,
    registry: &AttributeRegistry,
    now: &EffectTime,
  ) -> Option<Self> {
    let definition: &Effect = effects.get(active.effect)?;

    Some(Self {
      effect: String::from(effects.get_name(active.effect)?),
      source: GameEffectSourceReading::of(&active.source),
      applied_tick: active.applied,
      clock: active.end.map(EffectEnd::get_clock),
      remaining_s: active.end.map(|end| end.get_remaining(now).as_secs_f64()),
      stacks: active.stacks,
      modifiers: definition
        .modifiers
        .iter()
        .filter_map(|modifier| GameInspectModifier::of(modifier, registry))
        .collect(),
    })
  }

  /// Describes the effect: its name, stacks and time left, then its cause and tick, then each modifier.
  pub(crate) fn describe(&self) -> Vec<String> {
    let stacks: String = match self.stacks {
      1 => String::new(),
      stacks => format!(" ×{stacks}"),
    };
    let left: String = match (self.remaining_s, self.clock) {
      (Some(seconds), Some(EffectClock::Game)) => format!("{seconds:.1} s of game time left"),
      (Some(seconds), _) => format!("{seconds:.1} s left"),
      (None, _) => String::from("until removed"),
    };

    [
      format!("{}{stacks}, {left}", self.effect),
      format!("  by {}, tick {}", self.source.describe(), self.applied_tick),
    ]
    .into_iter()
    .chain(
      self
        .modifiers
        .iter()
        .map(|modifier| format!("  {}", modifier.describe())),
    )
    .collect()
  }
}
