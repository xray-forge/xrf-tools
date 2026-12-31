//! Actions run by a command between ticks as rules and scripts run them within one.

use std::f32::consts::FRAC_PI_2;

use xrf_game_contract::{CreatureIntent, CreatureRequests, MovementHeading};
use xrf_game_definition::DefinitionLoader;
use xrf_game_expression::{ExpressionRole, ExpressionRoleEntity, ExpressionRoles};
use xrf_game_facts::{FactValue, FactValues};
use xrf_game_objects::ObjectId;
use xrf_game_script::{
  CreatureError, GameAction, GameActionCall, GameActionCommand, GameActionError, GameObjectApi, KnockDownAction,
  LaunchAction, VelocitySpace,
};
use xrf_math::glam::Vec3;

use crate::fixtures::combat_fixtures::{add_shooter, armed_state};
use crate::fixtures::definition_fixtures::{create_loader, read_definitions, read_scenarios};
use crate::fixtures::fixture_states::{player_id, static_data_mut};
use crate::spawn::game_definitions::GameDefinitions;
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
      let command: GameActionCommand = GameActionCommand::new(action, Some(stalker.get_raw()))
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

  let command: GameActionCommand = GameActionCommand::new("launch", Some(stalker.get_raw()))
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
  let raw: Option<u64> = Some(stalker.get_raw());
  let mut refuse =
    |command: GameActionCommand| -> String { game.run_action(&command).expect_err("a refusal").to_string() };

  assert_eq!(
    refuse(GameActionCommand::new("lanch", raw)),
    "no action is named 'lanch'; did you mean 'launch'?"
  );
  assert_eq!(
    refuse(GameActionCommand::new("stagger", None)),
    GameActionError::MissingObject.to_string()
  );
  assert_eq!(
    refuse(GameActionCommand::new("add_fact", raw)),
    GameActionError::UnexpectedObject.to_string()
  );
  assert_eq!(
    refuse(GameActionCommand::new("stagger", raw)),
    GameActionError::Creature(CreatureError::NeverStaggers {
      object: stalker.get_raw()
    })
    .to_string()
  );
  assert_eq!(
    refuse(GameActionCommand::new("launch", raw).with_parameter("velocity", "0, 51, 0")),
    "parameter 'velocity': is 0, 51, 0, and takes a number from -50 to 50 metres a second"
  );
  assert!(refuse(GameActionCommand::new("launch", raw)).contains("velocity"));
  assert!(refuse(GameActionCommand::new("stagger", raw).with_parameter("force", "1")).contains("force"));
  assert_eq!(requests(&game, stalker), None);
}

#[test]
fn names_an_entity_by_an_object_s_id_the_actor_or_a_fact_and_by_nothing_else() {
  let (mut game, stalker): (GameState, ObjectId) = shooter();

  static_data_mut(&mut game).facts = read_definitions(
    "[fact.guide]\ntype = entity\n[fact.friend]\ntype = entity\n[fact.none]\ntype = entity\n[fact.robbed]\n",
  )
  .facts;

  let set = |game: &mut GameState, fact: &str, value: &str| -> Result<(), String> {
    game
      .run_action(
        &GameActionCommand::new("set_fact", None)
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
  assert_eq!(set(&mut game, "friend", "guide"), Ok(()));
  assert_eq!(get(&game, "friend"), Some(FactValue::Entity(Some(stalker))));
  assert_eq!(set(&mut game, "guide", "actor"), Ok(()));
  assert_eq!(get(&game, "guide"), Some(FactValue::Entity(Some(player_id()))));

  for (value, reason) in [
    ("90000", "the game has no object 90000"),
    (
      "subject",
      "'subject' is no entity: write an object's id, 'actor' or a fact that holds one",
    ),
    (
      "robbed",
      "the fact 'robbed' holds no entity: write an object's id, 'actor' or a fact that holds one",
    ),
  ] {
    assert_eq!(
      set(&mut game, "guide", value),
      Err(format!("cannot set the fact 'guide': {reason}"))
    );
  }

  assert_eq!(get(&game, "guide"), Some(FactValue::Entity(Some(player_id()))));

  // It holds nobody by that word, whatever a fact of the name holds.
  assert_eq!(set(&mut game, "none", "actor"), Ok(()));
  assert_eq!(set(&mut game, "guide", "none"), Ok(()));
  assert_eq!(get(&game, "guide"), Some(FactValue::Entity(None)));
}

#[test]
fn makes_the_command_of_a_written_action_with_its_lists_its_named_objects_and_only_what_it_declares() {
  // Nothing of the game emits or awaits the event, which it is warned of.
  let mut loader: DefinitionLoader = create_loader(
    "\
[level.zaton]

[entity.crate]

[placement.zaton.box]
entity = crate
position = 0, 0, 0

[event.found]
roles = item
",
  );
  let game: GameDefinitions = GameDefinitions::read(&mut loader, None);
  let (scenarios, _) = read_scenarios(
    "\
[scenario.search]
ticks = 1
objects.box = zaton.box
objects.other = zaton.box
script.act.do.1 = { action = launch, entity = actor, velocity = [0.1, 4.7, -2.3], space = local, colour = red }
script.act.do.2 = { action = emit_event, event = found, roles.item = box }
expect.alive = { when = always, if = is_alive(actor) }
",
    &game,
  );
  let actions: &[GameActionCall] = &scenarios.get("search").expect("the scenario").script["act"].r#do;
  let (_, stalker): (GameState, ObjectId) = shooter();
  let roles: ExpressionRoles = ["box", "other"]
    .into_iter()
    .map(|name| ExpressionRoleEntity {
      role: ExpressionRole::new(name),
      entity: stalker,
    })
    .collect();
  let mut emitted: GameActionCommand = GameActionCommand::new("emit_event", None)
    .with_parameter("event", "found")
    .with_parameter("roles.item", "box");

  emitted.roles.insert(String::from("box"), stalker.get_raw());

  assert_eq!(
    actions[0].create_command(Some(stalker), &roles),
    GameActionCommand::new("launch", Some(stalker.get_raw()))
      .with_parameter("velocity", "0.1, 4.7, -2.3")
      .with_parameter("space", "local")
  );
  assert_eq!(actions[1].create_command(None, &roles), emitted);
}
