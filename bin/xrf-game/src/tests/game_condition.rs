use std::time::Duration;

use xrf_game_attributes::{AttributeId, AttributeModifier, AttributeValues, ModifierOperation};
use xrf_game_effects::{
  EffectApplication, EffectDefinition, EffectDuration, EffectEvent, EffectId, EffectStacking, Effects, EffectsContext,
  StackPolicy,
};
use xrf_game_loop::{LoopState, LoopStepper};
use xrf_game_objects::ObjectCreature;

use crate::read::game_read::GameRead;
use crate::read::inventory::game_inventory_read::GameInventoryRead;
use crate::read::inventory::game_inventory_report::GameInventoryReport;
use crate::state::game_condition_frame::GameConditionFrame;
use crate::state::game_effect_frame::GameEffectFrame;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;
use crate::tests::fixtures::{player_id, state};

/// One tick.
const STEP: Duration = Duration::from_millis(10);

/// Returns the player's current value of stored `attribute`.
fn get_attribute(game: &GameState, attribute: AttributeId) -> f32 {
  AttributeValues::new(
    &game.static_data.attributes,
    game.world.stores.attributes.get(player_id()),
  )
  .get_value(attribute)
}

#[test]
fn the_player_hungers_as_game_time_runs() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, state());

  for _ in 0..100 {
    stepper.step([]).expect("a step");
  }

  let game: &GameState = stepper.get_state();
  let game_seconds: f32 = STEP.as_secs_f32() * 100.0 * game.progress.time.get_clock().factor;
  let expected: f32 = 1.0 - game.static_data.metabolism.satiety_rate * game_seconds;
  let satiety: f32 = get_attribute(game, AttributeId::SATIETY);

  assert!(satiety < 1.0, "the player did not hunger");
  // A hundred small steps round a little apart from one large one.
  assert!((satiety - expected).abs() < 1e-5, "{satiety} is not {expected}");
}

#[test]
fn a_booster_raises_the_players_carry_limit_until_it_runs_out_in_real_time() {
  let mut game: GameState = state();

  // A creature, so the frame shows its condition.
  game
    .world
    .objects
    .set_creature(player_id(), ObjectCreature { health: 1.0 });

  let booster: EffectDefinition = EffectDefinition {
    key: String::from("drug_booster:boost_max_weight"),
    duration: EffectDuration::HasDuration(STEP * 5),
    changes: Vec::new(),
    modifiers: vec![AttributeModifier {
      attribute: AttributeId::CARRY_WEIGHT,
      operation: ModifierOperation::Add,
      magnitude: 20.0,
    }],
    stacking: EffectStacking {
      group: String::from("boost_max_weight"),
      policy: StackPolicy::Replace,
    },
  };
  let effect: EffectId = game
    .static_data
    .effects
    .add(booster, &game.static_data.attributes)
    .expect("a new effect");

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
  let condition: GameConditionFrame = stepper
    .get_state()
    .get_frame()
    .condition
    .expect("the player's condition");

  // The frame lists the booster with its time left, for the HUD.
  assert_eq!(
    condition.effects,
    vec![GameEffectFrame {
      key: String::from("drug_booster:boost_max_weight"),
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
