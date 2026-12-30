use xrf_game_attributes::{AttributeId, CreatureAttributes};
use xrf_game_effects::{
  EffectApplication, EffectDefinitions, EffectEvent, EffectEventKind, EffectId, EffectSource, EffectTime, Effects,
  EffectsContext,
};
use xrf_game_loop::{LoopModelRead, LoopOutcome, LoopState, LoopStepper, LoopTime};
use xrf_game_objects::{EntityName, ObjectCreature, ObjectId};

use crate::fixtures::definition_fixtures::read_definitions;
use crate::fixtures::fixture_states::{
  NEXT_LEVEL, STEP, give_travel_graph, next_level, patrol_state, player_id, state, static_data_mut, time_of_day_ms,
  walker_id, world_command,
};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::model::condition::game_condition_model_read::GameConditionModelRead;
use crate::state::game_attribute_command::GameAttributeCommand;
use crate::state::game_command::GameCommand;
use crate::state::game_effect_command::GameEffectCommand;
use crate::state::game_effect_error::GameEffectError;
use crate::state::game_error::GameError;
use crate::state::game_event::GameEvent;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;
use crate::time::game_time_command::GameTimeCommand;

/// The fixtures' day runs ten game seconds in a second of play, so `game_day` lasts three.
const EFFECTS: &str = "\
[effect.play]
duration = 2
modifiers.1.attribute = carry_weight
modifiers.1.magnitude = 5

[effect.game_day]
duration = 30
clock = game
modifiers.1.attribute = carry_weight
modifiers.1.magnitude = 5

[effect.lasting]
duration = infinite
modifiers.1.attribute = carry_weight
modifiers.1.magnitude = 5
";

fn read_effects(text: &str) -> EffectDefinitions {
  read_definitions(text).effects
}

/// Puts the effects `names` on `target` before the first tick.
fn put_on(game: &mut GameState, target: ObjectId, names: &[&str]) {
  let effects: Vec<EffectId> = names
    .iter()
    .map(|name| game.static_data.effects.find(name).expect("a defined effect"))
    .collect();

  Effects::apply(
    EffectApplication {
      target,
      effects: &effects,
      source: &EffectSource::Item {
        item: target,
        entity: EntityName::new("test"),
      },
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
        game: game.progress.time.get_elapsed(),
      },
    },
  );
}

/// The player does not hunger, so only its effects move the condition's key.
fn affected_state(names: &[&str]) -> GameState {
  let mut game: GameState = state();

  static_data_mut(&mut game).effects = read_effects(EFFECTS);
  static_data_mut(&mut game).metabolism.satiety_rate = 0.0;
  game
    .world
    .objects
    .set_creature(player_id(), ObjectCreature { health: 1.0 });
  game.world.objects.bring_online(player_id(), 0);
  put_on(&mut game, player_id(), names);

  game
}

fn list_remaining(game: &GameState) -> Vec<Option<u64>> {
  GameConditionModelRead
    .build(game)
    .expect("a condition")
    .effects
    .iter()
    .map(|effect| effect.remaining)
    .collect()
}

#[test]
fn the_condition_counts_the_seconds_of_play_left_on_either_clock_and_its_key_moves_with_them() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| affected_state(&["play", "game_day", "lasting"]));
  let mut told: Vec<(u64, Vec<Option<u64>>)> = Vec::new();
  let mut key = GameConditionModelRead.find_key(stepper.get_state());
  let mut still: usize = 0;

  for tick in 0..310 {
    stepper.step([]);

    let next = GameConditionModelRead.find_key(stepper.get_state());
    let remaining: Vec<Option<u64>> = list_remaining(stepper.get_state());

    if told.last().is_none_or(|(_, last)| *last != remaining) {
      assert!(tick == 0 || next != key, "tick {tick}: the key stood still");
      told.push((tick, remaining));
    } else if next == key {
      still += 1;
    }

    key = next;
  }

  // An effect that ends at tick 200 is on until that tick is stepped, so 1 is the last second shown.
  assert_eq!(
    told,
    [
      (0, vec![Some(2), Some(3), None]),
      (99, vec![Some(1), Some(2), None]),
      (199, vec![Some(1), Some(1), None]),
      (200, vec![Some(1), None]),
      (300, vec![None]),
    ]
  );
  assert!(still > 200, "the key stands still between them, {still}");
}

#[test]
fn time_advanced_ends_an_effect_of_the_game_clock_and_leaves_one_of_the_simulation() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| affected_state(&["play", "game_day"]));
  let time_of_day: u32 = {
    let now: f32 = stepper.get_state().progress.time.get_time_of_day();

    (time_of_day_ms(0, 0) + (now as u32 + 3_600) * 1_000) % time_of_day_ms(24, 0)
  };

  stepper.step([world_command(GameWorldCommand::Time(GameTimeCommand::AdvanceTo {
    time_of_day,
  }))]);

  assert_eq!(list_remaining(stepper.get_state()), [Some(2)]);
}

#[test]
fn a_load_while_paused_shows_the_time_left_that_the_save_had() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| affected_state(&["play"]));

  stepper.run([], 10);

  let body: Vec<u8> = stepper.save();

  stepper.load(10, &body);

  assert_eq!(list_remaining(stepper.get_state()), [Some(2)]);
}

#[test]
fn a_level_left_takes_the_effects_of_its_creatures_and_leaves_the_players() {
  let mut game: GameState = patrol_state();

  give_travel_graph(&mut game);
  static_data_mut(&mut game).effects = read_effects(EFFECTS);

  for target in [walker_id(), player_id()] {
    put_on(&mut game, target, &["lasting"]);
  }

  let lasting: EffectId = game.static_data.effects.find("lasting").expect("the effect");
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, game);
  let events: Vec<GameEvent> = stepper
    .step([world_command(GameWorldCommand::ReplaceLevel(Box::new(next_level(
      Some(*NEXT_LEVEL),
      None,
    ))))])
    .expect("a step");
  let told: Vec<&EffectEvent> = events
    .iter()
    .filter_map(|event| match event {
      GameEvent::Effect(event) => Some(event),
      _ => None,
    })
    .collect();

  assert_eq!(told.len(), 1, "{told:?}");
  assert_eq!(
    (told[0].kind, told[0].target, told[0].effect),
    (EffectEventKind::Removed, walker_id(), lasting)
  );

  let holders: Vec<ObjectId> = stepper
    .get_state()
    .world
    .stores
    .effects
    .iter()
    .map(|(id, _)| id)
    .collect();

  assert_eq!(holders, [player_id()]);
}

#[test]
fn a_save_read_with_changed_effects_sums_their_modifiers_again() {
  let mut game: GameState = affected_state(&["play", "lasting"]);
  let get_flat = |saved: &GameSaved| {
    saved
      .world
      .stores
      .attributes
      .get(player_id())
      .and_then(|row| row.get_aggregate(AttributeId::CARRY_WEIGHT))
      .map(|sum| sum.apply(0.0))
  };
  let mut saved: GameSaved = game.take_saved();

  assert_eq!(get_flat(&saved), Some(10.0));

  static_data_mut(&mut game).effects = read_effects(&EFFECTS.replace("magnitude = 5", "magnitude = 7"));
  saved.reconcile(&game.static_data, &Default::default());

  assert_eq!(get_flat(&saved), Some(14.0));
}

fn apply_command(effect: &str) -> GameCommand {
  world_command(GameWorldCommand::ChangeEffects(GameEffectCommand::Apply {
    creature: player_id().get_raw(),
    effect: String::from(effect),
  }))
}

fn attribute_command(attribute: &str, value: f32) -> GameCommand {
  world_command(GameWorldCommand::SetAttribute(GameAttributeCommand {
    creature: player_id().get_raw(),
    attribute: String::from(attribute),
    value,
  }))
}

#[test]
fn commands_put_effects_on_and_take_them_off_in_the_tick_that_takes_them() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| affected_state(&[]));
  let creature: u64 = player_id().get_raw();

  // The first tick ever, whose length the effect's end needs.
  stepper.step([apply_command("play"), apply_command("lasting")]);

  assert_eq!(list_remaining(stepper.get_state()), [Some(2), None]);

  stepper.step([world_command(GameWorldCommand::ChangeEffects(
    GameEffectCommand::Remove {
      creature,
      effect: String::from("play"),
    },
  ))]);

  assert_eq!(list_remaining(stepper.get_state()), [None]);

  stepper.step([
    apply_command("game_day"),
    world_command(GameWorldCommand::ChangeEffects(GameEffectCommand::RemoveAll {
      creature,
    })),
  ]);

  assert_eq!(list_remaining(stepper.get_state()), []);
  assert!(stepper.get_state().world.stores.effect_requests.is_empty());
}

#[test]
fn a_load_keeps_the_requests_that_no_step_has_answered() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
    let mut game: GameState = affected_state(&["game_day"]);
    let remove = GameWorldCommand::ChangeEffects(GameEffectCommand::Remove {
      creature: player_id().get_raw(),
      effect: String::from("game_day"),
    });

    for command in [world_command(remove), apply_command("play")] {
      assert!(matches!(game.apply(command), LoopOutcome::Taken));
    }

    game
  });
  let body: Vec<u8> = stepper.save();

  stepper.load(0, &body);

  assert!(!stepper.get_state().world.stores.effect_requests.is_empty());

  stepper.step([]);

  assert_eq!(list_remaining(stepper.get_state()), [Some(2)]);
}

#[test]
fn a_command_sets_a_stored_attribute_within_its_range() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| affected_state(&[]));
  let get = |stepper: &SyncTestStepper, attribute: AttributeId| {
    let game: &GameState = stepper.get_state();

    game
      .world
      .stores
      .attributes
      .get(player_id())
      .and_then(|row: &CreatureAttributes| row.get_base(attribute, &game.static_data.attributes))
  };

  stepper.step([attribute_command("satiety", 0.25), attribute_command("alcohol", 7.0)]);

  assert_eq!(get(&stepper, AttributeId::SATIETY), Some(0.25));
  // The player sobers a little in the same tick.
  assert!(get(&stepper, AttributeId::ALCOHOL).is_some_and(|value| (0.99..=1.0).contains(&value)));
}

#[test]
fn refuses_effects_and_attributes_it_does_not_know_and_creatures_that_cannot_have_them() {
  let mut game: GameState = affected_state(&[]);
  let mut refuse = |command: GameCommand| match game.apply(command) {
    LoopOutcome::Refused(GameError::Effect(error)) => error,
    outcome => panic!("{outcome:?}"),
  };

  assert!(matches!(
    refuse(apply_command("lastin")),
    GameEffectError::UnknownEffect { reason } if reason.contains("'lasting'")
  ));
  assert!(matches!(
    refuse(attribute_command("satiet", 1.0)),
    GameEffectError::UnknownAttribute { reason } if reason.contains("'satiety'")
  ));
  assert_eq!(
    refuse(attribute_command("carry_weight", 1.0)),
    GameEffectError::NotStored {
      attribute: String::from("carry_weight")
    }
  );
  assert!(matches!(
    refuse(attribute_command("satiety", f32::NAN)),
    GameEffectError::NotFinite { .. }
  ));
  assert_eq!(
    refuse(world_command(GameWorldCommand::ChangeEffects(
      GameEffectCommand::RemoveAll { creature: 9_999 }
    ))),
    GameEffectError::NoCreature { creature: 9_999 }
  );

  game
    .world
    .objects
    .set_creature(player_id(), ObjectCreature { health: 0.0 });

  assert!(matches!(
    game.apply(apply_command("play")),
    LoopOutcome::Refused(GameError::Effect(GameEffectError::NoCreature { .. }))
  ));
}
