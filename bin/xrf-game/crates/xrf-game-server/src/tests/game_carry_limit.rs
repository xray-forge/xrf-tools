use xrf_collections::BTreeMap;
use xrf_game_attributes::{AttributeId, AttributeModifier, ModifierOperation};
use xrf_game_effects::{
  EffectApplication, EffectDefinition, EffectDefinitions, EffectDuration, EffectEvent, EffectId, EffectStacking,
  Effects, EffectsContext,
};
use xrf_game_loop::{LoopModelRead, LoopStepper};
use xrf_game_objects::ObjectCreature;
use xrf_game_state::fixtures::fixture_states::{STEP, player_id, state, static_data_mut};
use xrf_game_state::{GameConditionModel, GameConditionModelRead, GameEffectModel, GameEvent, GameState};

use crate::read::game_read::GameRead;
use crate::read::inventory::game_inventory_read::GameInventoryRead;
use crate::read::inventory::game_inventory_report::GameInventoryReport;

#[test]
fn a_booster_raises_the_players_carry_limit_until_it_runs_out_in_real_time() {
  let mut game: GameState = state();

  // A creature, so its condition model shows.
  game
    .world
    .objects
    .set_creature(player_id(), ObjectCreature { health: 1.0 });

  let booster: EffectDefinition = EffectDefinition {
    duration: EffectDuration::HasDuration(STEP * 5),
    changes: Vec::new(),
    modifiers: vec![AttributeModifier {
      attribute: AttributeId::CARRY_WEIGHT,
      operation: ModifierOperation::Add,
      magnitude: 20.0,
    }],
    stacking: EffectStacking::default(),
  };
  let definitions: EffectDefinitions = EffectDefinitions::new(BTreeMap::from([(
    String::from("drug_booster_boost_max_weight"),
    booster,
  )]));
  let effect: EffectId = definitions
    .find("drug_booster_boost_max_weight")
    .expect("the booster's effect");

  static_data_mut(&mut game).effects = definitions;

  Effects::apply(
    EffectApplication {
      target: player_id(),
      effects: &[effect],
      source: "drug_booster",
    },
    EffectsContext {
      definitions: &game.static_data.effects,
      registry: &game.static_data.attributes,
      active: &mut game.world.stores.effects,
      attributes: &mut game.world.stores.attributes,
      events: &mut Vec::new(),
      changes: &mut Vec::new(),
      tick: 0,
    },
  );

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, game);
  let load = |stepper: &LoopStepper<GameState>| {
    let game: &GameState = stepper.get_state();

    *game
      .world
      .stores
      .stamina
      .get(player_id())
      .expect("the player's stamina")
      .get_load()
  };

  stepper.step([]).expect("a step");

  let boosted = load(&stepper);
  let read: GameInventoryReport = GameInventoryRead { owner: None }.read(&stepper);
  let condition: GameConditionModel = GameConditionModelRead
    .build(stepper.get_state())
    .expect("the player's condition");

  // The condition model lists the booster with its time left, for the HUD.
  assert_eq!(
    condition.effects,
    vec![GameEffectModel {
      key: String::from("drug_booster_boost_max_weight"),
      remaining: Some(STEP * 4),
      stacks: 1,
    }]
  );
  assert!(condition.health > 0.0 && condition.satiety > 0.0 && condition.bleeding == 0.0);

  // The inventory read reports the limits stamina weighs.
  assert!((read.inventory.max_weight_kg - boosted.max_carry).abs() < 1e-4);
  let mut events: Vec<GameEvent> = Vec::new();

  for _ in 0..5 {
    events.extend(stepper.step([]).expect("a step"));
  }

  let plain = load(&stepper);

  assert!((boosted.max_carry - plain.max_carry - 20.0).abs() < 1e-4);
  assert!((boosted.extra - plain.extra - 20.0).abs() < 1e-4);
  assert!(events.contains(&GameEvent::Effect(EffectEvent::Expired {
    target: player_id(),
    effect,
  })));
  assert!(stepper.get_state().world.stores.effects.get(player_id()).is_none());
}
