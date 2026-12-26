use xrf_game_attributes::{AttributeId, AttributeValues};
use xrf_game_effects::ActiveEffects;
use xrf_game_loop::LoopModelRead;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::model::condition::game_condition_model::GameConditionModel;
use crate::model::condition::game_effect_model::GameEffectModel;
use crate::model::game_model_key::GameModelKey;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

/// Subscribed read of the player's condition for the HUD's bars; `None` while the player is no creature. Keyed by the
/// creatures table and the player's stamina, attribute, wound and effect rows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GameConditionModelRead;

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
      .and_then(|record| state.static_data.health.get(&record.section))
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
            .filter_map(|effect| {
              Some(GameEffectModel {
                key: String::from(state.static_data.effects.get_name(effect.effect)?),
                remaining: effect.remaining,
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
