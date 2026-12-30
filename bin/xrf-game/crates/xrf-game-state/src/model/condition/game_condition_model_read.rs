use xrf_game_attributes::{AttributeId, AttributeValues};
use xrf_game_effects::{ActiveEffects, EffectEnd, EffectTime};
use xrf_game_loop::LoopModelRead;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::model::condition::game_condition_model::GameConditionModel;
use crate::model::condition::game_effect_model::GameEffectModel;
use crate::model::game_model_key::GameModelKey;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;
use crate::time::game_time::GameTime;

/// Subscribed read of the player's condition; `None` while the player is not a creature.
///
/// Keyed by the creatures table, the player's stamina, attribute, wound and effect rows, and the seconds left of each
/// effect, as an effect's row stays as it is while time passes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GameConditionModelRead;

impl GameConditionModelRead {
  /// Returns the seconds of play until each effect on the player ends, whole and rounded up, so at least 1 for one that
  /// is still on; `None` for one that lasts until it is removed.
  fn list_remaining(state: &GameState) -> impl Iterator<Item = Option<u64>> + '_ {
    let time: &GameTime = &state.progress.time;
    let now: EffectTime = time.get_effect_time(&time.get_loop_time());
    let factor: f64 = f64::from(time.get_clock().factor);

    state
      .world
      .stores
      .effects
      .get(state.world.player)
      .map_or(&[][..], |active: &ActiveEffects| active.effects.as_slice())
      .iter()
      .map(move |effect| {
        let end: EffectEnd = effect.end?;
        let remaining: f64 = end.get_remaining(&now).as_secs_f64();

        let played: f64 = match end {
          EffectEnd::Simulation(_) => remaining,
          EffectEnd::Game(_) => remaining / factor,
        };

        Some((played.ceil() as u64).max(1))
      })
  }
}

impl LoopModelRead<GameState> for GameConditionModelRead {
  type Model = Option<GameConditionModel>;
  type Key = GameModelKey;

  fn find_key(&self, state: &GameState) -> GameModelKey {
    let stores: &GameStores = &state.world.stores;
    let player: ObjectId = state.world.player;

    GameModelKey::new(
      vec![state.world.objects.get_creatures().get_stamp()],
      vec![
        stores.stamina.get_changed_tick(player),
        stores.attributes.get_changed_tick(player),
        stores.health.wounds.get_changed_tick(player),
        stores.effects.get_changed_tick(player),
      ],
      state.progress.time.get_tick(),
    )
    .with_values(
      Self::list_remaining(state)
        .map(|remaining| remaining.unwrap_or(u64::MAX))
        .collect(),
    )
  }

  fn build(&self, state: &GameState) -> Option<GameConditionModel> {
    let objects: &ObjectRegistry = &state.world.objects;
    let player: ObjectId = state.world.player;
    let health: f32 = objects.get_creatures().get(player)?.health;
    let values: AttributeValues<'_> =
      AttributeValues::new(&state.static_data.attributes, state.world.stores.attributes.get(player));
    let bleeding: f32 = objects
      .get_records()
      .get(player)
      .and_then(|record| state.static_data.health.get(&record.entity))
      .zip(state.world.stores.health.wounds.get(player))
      .map_or(0.0, |(config, wounds)| {
        wounds.get_bleeding(config.health.condition.bleeding_factor)
      });
    let effects: Vec<GameEffectModel> =
      state
        .world
        .stores
        .effects
        .get(player)
        .map_or_else(Vec::new, |active: &ActiveEffects| {
          active
            .effects
            .iter()
            .zip(Self::list_remaining(state))
            .filter_map(|(effect, remaining)| {
              Some(GameEffectModel {
                key: String::from(state.static_data.effects.get_name(effect.effect)?),
                remaining,
                stacks: effect.stacks,
              })
            })
            .collect()
        });

    Some(GameConditionModel {
      health,
      power: state
        .world
        .stores
        .stamina
        .get(player)
        .map_or(1.0, |stamina| stamina.get_value()),
      satiety: values.get_value(AttributeId::SATIETY),
      radiation: values.get_value(AttributeId::RADIATION),
      bleeding,
      effects,
    })
  }
}
