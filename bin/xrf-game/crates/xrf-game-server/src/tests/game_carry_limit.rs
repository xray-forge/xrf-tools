use xrf_collections::BTreeMap;
use xrf_game_attributes::{AttributeModifierDefinition, AttributeName, ModifierOperation};
use xrf_game_effects::{
  EffectApplication, EffectClock, EffectDefinition, EffectDefinitions, EffectDuration, EffectEvent, EffectEventKind,
  EffectId, EffectSource, EffectStacking, EffectTime, Effects, EffectsContext,
};
use xrf_game_loop::{LoopModelRead, LoopStepper, LoopTime};
use xrf_game_objects::{EntityName, ObjectCreature};
use xrf_game_state::fixtures::fixture_states::{STEP, player_id, state, static_data_mut};
use xrf_game_state::{GameConditionModel, GameConditionModelRead, GameEffectModel, GameEvent, GameState};

use crate::read::game_read::GameRead;
use crate::read::inventory::game_inventory_read::GameInventoryRead;
use crate::read::inventory::game_inventory_report::GameInventoryReport;

#[test]
fn a_booster_raises_the_players_carry_limit_until_it_runs_out_in_real_time() {
  let mut game: GameState = state();

  // A creature, so it has a condition model.
  game
    .world
    .objects
    .set_creature(player_id(), ObjectCreature { health: 1.0 });

  let booster: EffectDefinition = EffectDefinition {
    duration: EffectDuration::HasDuration(STEP * 5),
    changes: Vec::new(),
    modifiers: vec![AttributeModifierDefinition {
      attribute: AttributeName::new("carry_weight"),
      operation: ModifierOperation::Add,
      magnitude: 20.0,
    }],
    clock: EffectClock::Simulation,
    stacking: EffectStacking::default(),
  };
  let definitions: EffectDefinitions = EffectDefinitions::new(
    BTreeMap::from([(String::from("drug_booster_boost_max_weight"), booster)]),
    &game.static_data.attributes,
  );
  let effect: EffectId = definitions
    .find("drug_booster_boost_max_weight")
    .expect("the booster's effect");

  let source: EffectSource = EffectSource::Item {
    item: player_id(),
    entity: EntityName::new("drug_booster"),
  };

  static_data_mut(&mut game).effects = definitions;

  Effects::apply(
    EffectApplication {
      target: player_id(),
      effects: &[effect],
      source: &source,
    },
    &mut Vec::new(),
    EffectsContext {
      definitions: &game.static_data.effects,
      registry: &game.static_data.attributes,
      active: &mut game.world.stores.effects,
      attributes: &mut game.world.stores.attributes,
      events: &mut Vec::new(),
      time: EffectTime {
        simulation: LoopTime::new(STEP),
        game: 0,
      },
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

  assert_eq!(
    condition.effects,
    vec![GameEffectModel {
      key: String::from("drug_booster_boost_max_weight"),
      remaining: Some(1),
      stacks: 1,
    }]
  );
  assert!(condition.health > 0.0 && condition.satiety > 0.0 && condition.bleeding == 0.0);

  assert!((read.inventory.max_weight_kg - boosted.max_carry).abs() < 1e-4);
  let mut events: Vec<GameEvent> = Vec::new();

  // It ends five ticks after tick 0, once that tick has weighed the load.
  for _ in 0..6 {
    events.extend(stepper.step([]).expect("a step"));
  }

  let plain = load(&stepper);

  assert!((boosted.max_carry - plain.max_carry - 20.0).abs() < 1e-4);
  assert!((boosted.extra - plain.extra - 20.0).abs() < 1e-4);
  assert!(events.contains(&GameEvent::Effect(EffectEvent {
    kind: EffectEventKind::Expired,
    target: player_id(),
    effect,
    source,
  })));
  assert!(stepper.get_state().world.stores.effects.get(player_id()).is_none());
}
