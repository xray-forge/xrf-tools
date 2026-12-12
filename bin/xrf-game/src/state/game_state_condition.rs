use xrf_game_attributes::{AttributeId, AttributeValues};
use xrf_game_effects::ActiveEffects;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::state::game_condition_frame::GameConditionFrame;
use crate::state::game_effect_frame::GameEffectFrame;
use crate::state::game_state::GameState;

impl GameState {
  /// The player's condition for the frame; `None` while the player is no creature.
  pub(crate) fn get_condition_frame(&self) -> Option<GameConditionFrame> {
    let objects: &ObjectRegistry = &self.world.objects;
    let player: ObjectId = self.world.player;
    let health: f32 = objects.get_creatures().get(player)?.health;
    let values: AttributeValues<'_> =
      AttributeValues::new(&self.static_data.attributes, self.world.stores.attributes.get(player));
    let bleeding: f32 = objects
      .get_records()
      .get(player)
      .and_then(|record| self.static_data.health.get(&record.section))
      .zip(self.world.stores.health.wounds.get(player))
      .map_or(0.0, |(config, wounds)| {
        wounds.get_bleeding(config.condition.bleeding_factor)
      });
    let effects: Vec<GameEffectFrame> =
      self
        .world
        .stores
        .effects
        .get(player)
        .map_or_else(Vec::new, |active: &ActiveEffects| {
          active
            .effects
            .iter()
            .filter_map(|effect| {
              Some(GameEffectFrame {
                key: self.static_data.effects.get(effect.effect)?.key.clone(),
                remaining: effect.remaining,
                stacks: effect.stacks,
              })
            })
            .collect()
        });

    Some(GameConditionFrame {
      health,
      power: self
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
