use serde::Serialize;
use xrf_game_attributes::AttributeRegistry;
use xrf_game_effects::{ActiveEffect, Effect, EffectClock, EffectDefinitions, EffectEnd, EffectSource, EffectTime};
use xrf_game_objects::{EntityName, ObjectId};

use crate::read::inspect::game_inspect_modifier::GameInspectModifier;

/// Lasting effect on an inspected creature, with its cause and the time it has left.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectEffect {
  /// Name of its definition.
  pub(crate) effect: String,
  /// Kind of its cause: `item` or `command`.
  pub(crate) source: &'static str,
  /// Id of the item used, kept once a spent item is gone; null for another cause.
  pub(crate) item_id: Option<u64>,
  /// Entity of the item used; null for another cause.
  pub(crate) item_entity: Option<String>,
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
    let (source, item): (&'static str, Option<(ObjectId, &EntityName)>) = match &active.source {
      EffectSource::Item { item, entity } => ("item", Some((*item, entity))),
      EffectSource::Command => ("command", None),
    };

    Some(Self {
      effect: String::from(effects.get_name(active.effect)?),
      source,
      item_id: item.map(|(id, _)| id.get_raw()),
      item_entity: item.map(|(_, entity)| String::from(entity.as_str())),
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
    let cause: String = match (self.item_id, &self.item_entity) {
      (Some(id), Some(entity)) => format!("item {id} {entity}"),
      _ => String::from(self.source),
    };

    [
      format!("{}{stacks}, {left}", self.effect),
      format!("  by {cause}, tick {}", self.applied_tick),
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
