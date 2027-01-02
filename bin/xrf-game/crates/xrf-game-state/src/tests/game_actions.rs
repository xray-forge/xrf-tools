//! Actions run by a command between ticks as rules and scripts run them within one.

use std::f32::consts::FRAC_PI_2;

use xrf_game_contract::{CreatureIntent, CreatureRequests, MovementHeading};
use xrf_game_expression::ExpressionObject;
use xrf_game_facts::{FactValue, FactValues};
use xrf_game_objects::{ObjectCreature, ObjectId};
use xrf_game_script::{
  AttackAction, CreatureError, GameAction, GameActionCommand, GameActionError, GameObjectApi, KnockDownAction,
  LaunchAction, VelocitySpace,
};
use xrf_math::glam::Vec3;

use crate::fixtures::combat_fixtures::{add_shooter, armed_state};
use crate::fixtures::definition_fixtures::read_definitions;
use crate::fixtures::fixture_states::{player_id, static_data_mut};
use crate::state::game_state::GameState;

fn shooter() -> (GameState, ObjectId) {
  let mut game: GameState = armed_state();
  let stalker: ObjectId = add_shooter(&mut game);

  (game, stalker)
}

fn requests(game: &GameState, id: ObjectId) -> Option<CreatureRequests> {
  game.world.stores.requests.get(id).cloned()
}

#[test]
fn asks_the_same_of_a_creature_by_a_command_as_by_a_script() {
  let velocity: Vec3 = Vec3::new(0.1, 4.7, -2.3);
  let (mut scripted, stalker): (GameState, ObjectId) = shooter();
  let mut api: GameObjectApi<'_> = scripted.open_scripts(0);

  for space in [VelocitySpace::World, VelocitySpace::Local] {
    assert_eq!(LaunchAction { velocity, space }.run(&mut api, stalker), Ok(()));
    assert_eq!(KnockDownAction { velocity, space }.run(&mut api, stalker), Ok(()));
  }

  api.close();

  let (mut commanded, _): (GameState, ObjectId) = shooter();

  for space in ["world", "local"] {
    for action in ["launch", "knock_down"] {
      let command: GameActionCommand = GameActionCommand::new(action)
        .with_object(stalker.get_raw())
        .with_parameter("velocity", "0.1, 4.7, -2.3")
        .with_parameter("space", space);

      assert_eq!(commanded.run_action(&command), Ok(()));
    }
  }

  assert!(requests(&scripted, stalker).is_some());
  assert_eq!(requests(&scripted, stalker), requests(&commanded, stalker));
}

#[test]
fn turns_a_local_velocity_to_the_creature_s_facing_and_adds_each_launch() {
  let (mut game, stalker): (GameState, ObjectId) = shooter();
  let mut place = game.world.objects.get_place(stalker).expect("a place");

  // A record's angle has the opposite sign, so it faces `+x`.
  place.direction.y = -FRAC_PI_2;
  game.world.objects.move_to(stalker, place);

  let command: GameActionCommand = GameActionCommand::new("launch")
    .with_object(stalker.get_raw())
    .with_parameter("velocity", "1, 2, 3")
    .with_parameter("space", "local");

  game.run_action(&command).expect("a launch");

  // An intent faces before a record does.
  let intent: CreatureIntent = CreatureIntent {
    heading: MovementHeading::of(Vec3::NEG_Z),
    ..CreatureIntent::default()
  };

  game.world.stores.intents.insert(stalker, intent, 0);
  game.run_action(&command).expect("a launch");

  let launch: Vec3 = requests(&game, stalker)
    .and_then(|asked| asked.launch)
    .expect("a launch");

  assert!(
    launch.abs_diff_eq(Vec3::new(3.0 - 1.0, 2.0 + 2.0, -1.0 - 3.0), 1e-5),
    "{launch}"
  );
}

#[test]
fn refuses_a_malformed_command_and_requests_nothing() {
  let (mut game, stalker): (GameState, ObjectId) = shooter();
  let mut refuse =
    |command: GameActionCommand| -> String { game.run_action(&command).expect_err("a refusal").to_string() };

  assert_eq!(
    refuse(GameActionCommand::new("lanch").with_object(stalker)),
    "no action is named 'lanch'; did you mean 'launch'?"
  );
  assert_eq!(
    refuse(GameActionCommand::new("stagger")),
    GameActionError::MissingObject.to_string()
  );
  assert_eq!(
    refuse(GameActionCommand::new("increment_fact").with_object(stalker)),
    GameActionError::UnexpectedObject.to_string()
  );
  assert_eq!(
    refuse(GameActionCommand::new("stagger").with_object(stalker)),
    GameActionError::Creature(CreatureError::NeverStaggers {
      object: stalker.get_raw()
    })
    .to_string()
  );
  assert_eq!(
    refuse(
      GameActionCommand::new("launch")
        .with_object(stalker)
        .with_parameter("velocity", "0, 51, 0")
    ),
    "parameter 'velocity': is 0, 51, 0, and takes a number from -50 to 50 metres a second"
  );
  assert!(refuse(GameActionCommand::new("launch").with_object(stalker)).contains("velocity"));
  assert!(
    refuse(
      GameActionCommand::new("stagger")
        .with_object(stalker)
        .with_parameter("force", "1")
    )
    .contains("force")
  );
  assert_eq!(requests(&game, stalker), None);
}

#[test]
fn refuses_an_attack_by_or_on_the_dead_and_on_itself() {
  let (mut game, stalker): (GameState, ObjectId) = shooter();
  let player: ObjectId = game.world.player;
  let object: u64 = stalker.get_raw();
  let attack = |game: &mut GameState, target: ObjectId| {
    let mut api: GameObjectApi<'_> = game.open_scripts(0);
    let outcome = AttackAction {
      target: ExpressionObject::Id(target),
    }
    .run(&mut api, stalker);

    api.close();

    outcome
  };
  let refusal = |error: CreatureError| Err(GameActionError::Creature(error));

  assert_eq!(
    attack(&mut game, stalker),
    refusal(CreatureError::TargetsItself { object })
  );
  game.world.objects.set_creature(player, ObjectCreature { health: 0.0 });
  assert_eq!(
    attack(&mut game, player),
    refusal(CreatureError::TargetDead {
      object: player.get_raw()
    })
  );
  game.world.objects.set_creature(stalker, ObjectCreature { health: 0.0 });
  assert_eq!(attack(&mut game, player), refusal(CreatureError::Dead { object }));
  assert!(game.world.stores.attacks.is_empty());
}

#[test]
fn names_an_object_by_its_id_the_actor_or_a_fact_and_by_nothing_else() {
  let (mut game, stalker): (GameState, ObjectId) = shooter();

  static_data_mut(&mut game).facts = read_definitions(
    "[fact.guide]\ntype = object\n[fact.friend]\ntype = object\n[fact.none]\ntype = object\n[fact.robbed]\n",
  )
  .facts;

  let set = |game: &mut GameState, fact: &str, value: &str| -> Result<(), String> {
    game
      .run_action(
        &GameActionCommand::new("set_fact")
          .with_parameter("fact", fact)
          .with_parameter("value", value),
      )
      .map_err(|error| error.to_string())
  };
  let get = |game: &GameState, fact: &str| -> Option<FactValue> {
    let definitions = &game.static_data.facts;

    FactValues::new(definitions, &game.progress.facts)
      .get(definitions.find(fact)?)
      .cloned()
  };

  assert_eq!(set(&mut game, "guide", &stalker.to_string()), Ok(()));
  assert_eq!(set(&mut game, "friend", "fact.guide"), Ok(()));

  // The object an action is done to is named the same way.
  let launch = |game: &mut GameState, object: &str| {
    game.run_action(
      &GameActionCommand::new("launch")
        .with_object(object)
        .with_parameter("velocity", "0, 1, 0"),
    )
  };

  assert_eq!(launch(&mut game, "fact.friend"), Ok(()));
  assert!(requests(&game, stalker).is_some());
  assert_eq!(launch(&mut game, "fact.none"), Err(GameActionError::ObjectNotFound));
  assert!(matches!(
    launch(&mut game, "event.subject"),
    Err(GameActionError::Object(_))
  ));
  assert_eq!(get(&game, "friend"), Some(FactValue::Object(Some(stalker))));
  assert_eq!(set(&mut game, "guide", "actor"), Ok(()));
  assert_eq!(get(&game, "guide"), Some(FactValue::Object(Some(player_id()))));

  assert_eq!(
    set(&mut game, "guide", "event.subject"),
    Err(String::from(
      "parameter 'value': 'event.subject' is known only to what waits for an event that has one"
    ))
  );

  for (value, reason) in [
    ("90000", "the game has no object 90000"),
    ("fact.robbed", "'fact.robbed' is of the type 'boolean', not 'object'"),
  ] {
    assert_eq!(
      set(&mut game, "guide", value),
      Err(format!("cannot set the fact 'guide': {reason}"))
    );
  }

  assert_eq!(get(&game, "guide"), Some(FactValue::Object(Some(player_id()))));

  // It holds nobody by that word, whatever a fact of the name holds.
  assert_eq!(set(&mut game, "none", "actor"), Ok(()));
  assert_eq!(set(&mut game, "guide", "none"), Ok(()));
  assert_eq!(get(&game, "guide"), Some(FactValue::Object(None)));
}
