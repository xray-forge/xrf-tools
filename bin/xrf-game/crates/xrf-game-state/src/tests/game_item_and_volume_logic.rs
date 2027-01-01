//! Rules and state machines that wait for items and volumes in a whole game: what wakes them, and what a save keeps.

use std::sync::Arc;
use std::time::Duration;

use xrf_game_definition::{DefinitionReference, DefinitionValue};
use xrf_game_facts::{FactValue, FactValues};
use xrf_game_inventory::InventoryCommand;
use xrf_game_loop::LoopStepper;
use xrf_game_movement::MovementCamera;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRecord, ObjectTransfer, PlacementKey};
use xrf_game_script::{
  GameAction, GameObjectApi, GiveLoadoutAction, LogicFiring, LogicSource, ScriptEvent, ScriptModule,
};
use xrf_game_serialization::StateReadNote;
use xrf_game_volumes::{LevelVolume, VolumeIndex, VolumeShape};
use xrf_math::glam::Vec3;

use crate::fixtures::combat_fixtures::add_shooter;
use crate::fixtures::definition_fixtures::{read_definitions, read_level_contents};
use crate::fixtures::fixture_states::{
  ARRIVAL, LEVEL, NEXT_LEVEL, SPAWN_LEVEL, give_travel_graph, next_level, player_control, player_id, record, set_fact,
  state, static_data_mut, world_command,
};
use crate::script::resolved_hooks::ResolvedHooks;
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;
use crate::state::level::game_level_entry::GameLevelEntry;

const TICK: Duration = Duration::from_millis(10);

/// Place of the zone's centre, away from where the player starts.
const ZONE_AT: Vec3 = Vec3::new(300.0, 0.0, 300.0);

/// A quest that wants a scanner carried into a zone, and a rule for each event of items and volumes. Nothing polls.
const SCANNER: &str = "\
[entity.scanner]
item = scanner

[item.scanner]
type = miscellaneous
weight = 1
cost = 1

[state_machine.quest]
initial = looking
autostart = true
states.looking.transitions.carrying = { if = item_count(actor, scanner) > 0, to = carrying }
states.carrying.transitions.looking = { if = item_count(actor, scanner) == 0, to = looking }
states.carrying.transitions.placed = { if = in_volume(actor, test_zone), to = placed }
states.placed.final = true

[rule.item_added]
when.event = item_added
if = subject == actor
do.1 = { action = set_health, entity = subject, health = 1 }

[rule.item_removed]
when.event = item_removed
if = subject == actor
do.1 = { action = set_health, entity = subject, health = 1 }

[rule.volume_entered]
when.event = volume_entered
if = subject == actor
do.1 = { action = set_health, entity = subject, health = 1 }

[rule.volume_exited]
when.event = volume_exited
if = subject == actor
do.1 = { action = set_health, entity = subject, health = 1 }
";

/// Returns the fixture game with [`SCANNER`]'s logic, a zone of 5 m at [`ZONE_AT`], and the scanner within the player's
/// reach.
fn open() -> (GameState, ObjectId) {
  let GameDefinitions {
    items,
    rules,
    state_machines,
    ..
  } = read_definitions(SCANNER);
  let mut game: GameState = state();
  let data = static_data_mut(&mut game);

  data.items = items;
  data.world_rules = rules;
  data.state_machines = state_machines;
  game.world.objects.bring_online(player_id(), 0);
  game
    .world
    .objects
    .create(
      ObjectRecord {
        placement: Some(zone_key()),
        ..record(String::from("test_zone"), "space_restrictor", ZONE_AT)
      },
      Some(*SPAWN_LEVEL),
    )
    .expect("an id for the zone");

  let lying: ObjectRecord = record(String::from("scanner"), "scanner", Vec3::new(0.0, 0.0, 1.5));
  let scanner: ObjectId = game
    .world
    .objects
    .create(lying, Some(*SPAWN_LEVEL))
    .expect("an id for the scanner");

  game.level.volumes = create_volumes();

  (game, scanner)
}

fn zone_key() -> PlacementKey {
  PlacementKey::new(Some("shore"), "test_zone").expect("a key")
}

fn create_volumes() -> VolumeIndex {
  VolumeIndex::new(vec![LevelVolume {
    placement: zone_key(),
    shapes: vec![VolumeShape::Sphere {
      center: ZONE_AT,
      radius: 5.0,
    }],
  }])
}

fn go(place: Vec3) -> GameCommand {
  world_command(GameWorldCommand::Pose(MovementCamera::looking_at(
    place,
    place + Vec3::Z,
  )))
}

fn give(command: InventoryCommand) -> GameCommand {
  player_control(GameControl::Inventory(command))
}

fn step(stepper: &mut LoopStepper<GameState>, ticks: usize) {
  for _ in 0..ticks {
    stepper.step([]).expect("a step");
  }
}

fn describe(game: &GameState, firing: &LogicFiring) -> String {
  let data = &game.static_data;

  match &firing.source {
    LogicSource::Rule(rule) => format!("{} {}", firing.tick, data.world_rules.get(*rule).expect("a rule").name),
    LogicSource::StateMachine { to, .. } => format!("{} {to}", firing.tick),
  }
}

/// Returns what fired, oldest first: `12 carrying`, or `13 item_added` for a rule.
fn list_fired(game: &GameState) -> Vec<String> {
  let mut fired: Vec<String> = game.logic_trace.iter().map(|firing| describe(game, firing)).collect();

  fired.reverse();

  fired
}

#[test]
fn a_quest_waits_for_an_item_and_a_volume_without_a_time() {
  let (game, scanner) = open();
  let item: u64 = scanner.get_raw();
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, game);

  step(&mut stepper, 3);
  stepper.step([give(InventoryCommand::Take { item })]).expect("a step");
  step(&mut stepper, 2);
  stepper.step([give(InventoryCommand::Drop { item })]).expect("a step");
  step(&mut stepper, 1);
  stepper.step([give(InventoryCommand::Take { item })]).expect("a step");
  step(&mut stepper, 1);
  stepper.step([go(ZONE_AT)]).expect("a step");
  step(&mut stepper, 1);
  stepper.step([go(Vec3::ZERO)]).expect("a step");

  let game: &GameState = stepper.get_state();

  assert_eq!(
    list_fired(game),
    [
      "0 looking",
      "3 item_added",
      "3 carrying",
      "6 item_removed",
      "6 looking",
      "8 item_added",
      "8 carrying",
      "10 volume_entered",
      "10 placed",
      "12 volume_exited",
    ]
  );

  let entered: &LogicFiring = game
    .logic_trace
    .iter()
    .find(|firing| describe(game, firing) == "10 volume_entered")
    .expect("the entrance");
  let volume: ObjectId = entered.roles.get("volume").expect("the zone");

  assert_eq!(
    game.world.objects.get_records().get(volume).map(|record| &*record.name),
    Some("test_zone")
  );
}

#[test]
fn a_quest_counts_an_item_in_a_bag_as_the_bag_is_taken_and_dropped() {
  let (mut game, scanner) = open();
  let bag: ObjectId = game
    .world
    .objects
    .create(
      record(String::from("bag"), "bag", Vec3::new(0.0, 0.0, 1.5)),
      Some(*SPAWN_LEVEL),
    )
    .expect("an id for the bag");
  let GameDefinitions { items, .. } = read_definitions(&format!(
    "{SCANNER}
[entity.bag]
item = bag

[item.bag]
type = miscellaneous
weight = 1
cost = 1
container.max_weight = 10
"
  ));

  static_data_mut(&mut game).items = items;
  // The dead put nothing into a bag.
  game
    .world
    .objects
    .set_creature(player_id(), ObjectCreature { health: 1.0 });
  assert!(game.world.objects.transfer(scanner, Some(bag), 0));

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, game);
  let item: u64 = bag.get_raw();

  step(&mut stepper, 3);
  stepper.step([give(InventoryCommand::Take { item })]).expect("a step");
  step(&mut stepper, 1);

  // Out of the bag and back into it, the player has the scanner all along.
  let scanner: u64 = scanner.get_raw();

  stepper
    .step([give(InventoryCommand::Take { item: scanner })])
    .expect("a step");
  stepper
    .step([give(InventoryCommand::Put {
      holder: item,
      item: scanner,
    })])
    .expect("a step");
  step(&mut stepper, 1);
  stepper.step([give(InventoryCommand::Drop { item })]).expect("a step");

  // The bag and the scanner each come and go once.
  assert_eq!(
    list_fired(stepper.get_state()),
    [
      "0 looking",
      "3 item_added",
      "3 item_added",
      "3 carrying",
      "8 item_removed",
      "8 item_removed",
      "8 looking",
    ]
  );
}

/// The volume goes with its level before the step that tells of the exit, and still wakes what waits by its name.
#[test]
fn wakes_what_waits_for_leaving_a_volume_when_its_level_is_left() {
  let (mut game, _) = open();
  let GameDefinitions { state_machines, .. } = read_definitions(
    "\
[state_machine.quest]
initial = away
autostart = true
states.away.transitions.inside = { if = in_volume(actor, test_zone), to = inside }
states.inside.transitions.left = { if = not in_volume(actor, test_zone), to = left }
states.left.final = true
",
  );

  static_data_mut(&mut game).state_machines = state_machines;
  give_travel_graph(&mut game);

  let zone: ObjectId = game
    .world
    .objects
    .find_by_placement("shore.test_zone")
    .expect("the zone");
  let mut record: ObjectRecord = game.world.objects.get_records().get(zone).expect("its record").clone();

  game.world.objects.release(zone);
  record.is_level_scoped = true;
  game
    .world
    .objects
    .create(record, Some(*LEVEL))
    .expect("an id for the zone");

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, game);

  stepper.step([go(ZONE_AT)]).expect("a step");
  step(&mut stepper, 2);
  assert_eq!(find_state(&stepper), "inside");

  stepper
    .step([world_command(GameWorldCommand::ReplaceLevel(Box::new(next_level(
      Some(*NEXT_LEVEL),
      None,
    ))))])
    .expect("a step");

  assert_eq!(
    stepper.get_state().world.objects.find_by_placement("shore.test_zone"),
    None
  );
  assert_eq!(find_state(&stepper), "left");
}

/// Both levels have a volume of one name, so the player only swaps one for the other.
#[test]
fn finds_the_volumes_of_the_level_entered_by_their_names() {
  let (mut game, _) = open();
  let definitions: GameDefinitions = read_definitions("[entity.space_restrictor]");
  let (contents, issues) = read_level_contents(
    &format!(
      "[placement.hilltop.test_zone]\nentity = space_restrictor\nposition = {}, {}, {}\nvisual = fire\n\
       volume.shapes.1.radius = 5\n",
      ARRIVAL.x, ARRIVAL.y, ARRIVAL.z
    ),
    "hilltop",
    &definitions,
  );

  assert!(issues.is_empty(), "{issues:?}");
  give_travel_graph(&mut game);

  let mut entry: GameLevelEntry = next_level(Some(*NEXT_LEVEL), None);

  entry.level.volumes = VolumeIndex::new(definitions.create_volumes("hilltop", &contents));
  entry.level.contents = contents;

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, game);
  let list_places = |stepper: &LoopStepper<GameState>| -> Vec<String> {
    stepper
      .get_state()
      .world
      .stores
      .volumes
      .get_rows()
      .iter()
      .filter(|row| row.creature == player_id())
      .map(|row| row.placement.to_string())
      .collect()
  };

  stepper.step([go(ZONE_AT)]).expect("a step");
  step(&mut stepper, 2);
  assert_eq!(list_places(&stepper), ["shore.test_zone"]);

  stepper
    .step([world_command(GameWorldCommand::ReplaceLevel(Box::new(entry)))])
    .expect("a step");

  let objects = &stepper.get_state().world.objects;
  let zone: ObjectId = objects.find_by_placement("hilltop.test_zone").expect("the zone");

  assert_eq!(list_places(&stepper), ["hilltop.test_zone"]);
  assert_eq!(
    objects.get_visuals().get(zone).map(|visual| &*visual.name),
    Some("fire")
  );
  assert!(
    stepper
      .get_state()
      .world
      .stores
      .volumes
      .is_inside(player_id(), "test_zone")
  );
}

#[test]
fn a_load_keeps_who_is_inside_and_a_transfer_no_step_has_seen() {
  let (game, scanner) = open();
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, game);

  stepper.step([go(ZONE_AT)]).expect("a step");
  step(&mut stepper, 2);

  let game: &GameState = stepper.get_state();
  let mut saved: GameSaved = game.take_saved();

  // As a command that the save follows before the next tick.
  assert!(saved.world.objects.transfer(scanner, Some(player_id()), 3));

  let transfers: Vec<ObjectTransfer> = saved.world.objects.take_lifecycle().get_transfers().to_vec();

  saved.progress.transfers.extend(transfers);

  let body: Vec<u8> = saved.encode(&game.static_data.get_state_keys()).expect("a save");
  let (mut loaded, _) = open();
  let (saved, notes): (GameSaved, Vec<StateReadNote>) = loaded.read_saved(&body).expect("read");

  assert!(notes.is_empty(), "{notes:?}");
  loaded.load_saved(saved).expect("loaded");

  let mut stepper: LoopStepper<GameState> = LoopStepper::at(TICK, 3, loaded);

  step(&mut stepper, 2);

  let fired: Vec<String> = list_fired(stepper.get_state())
    .iter()
    .filter_map(|line| Some(String::from(line.split_once(' ')?.1)))
    .collect();

  // Not entered anew, and found inside at once by the state that asks.
  assert_eq!(fired, ["item_added", "carrying", "placed"]);
}

/// The player and a bag with the scanner each count their own, as the scanner comes out of the bag and goes back while
/// the player carries both.
#[test]
fn wakes_each_subject_by_its_own_items_volumes_and_life() {
  const WATCHED: &str = "\
[entity.scanner]
item = scanner

[item.scanner]
type = miscellaneous
weight = 1
cost = 1

[entity.bag]
item = bag

[item.bag]
type = miscellaneous
weight = 1
cost = 1
container.max_weight = 10

[state_machine.carrier]
initial = empty
subject = true
states.empty.transitions.full = { if = item_count(subject, scanner) > 0, to = full }
states.full.transitions.empty = { if = item_count(subject, scanner) == 0, to = empty }

[state_machine.visitor]
initial = outside
subject = true
states.outside.transitions.inside = { if = in_volume(subject, test_zone), to = inside }
states.inside.transitions.outside = { if = not in_volume(subject, test_zone), to = outside }

[state_machine.patient]
initial = living
subject = true
states.living.transitions.dead = { if = not is_alive(subject), to = dead }
states.dead.final = true

[rule.begin]
when.event = weapon_jammed
do.1 = { action = start_state_machine, state_machine = carrier, entity = subject }
do.2 = { action = start_state_machine, state_machine = visitor, entity = subject }
do.3 = { action = start_state_machine, state_machine = patient, entity = subject }
";
  let (mut game, scanner) = open();
  let GameDefinitions {
    items,
    rules,
    state_machines,
    ..
  } = read_definitions(WATCHED);
  let data = static_data_mut(&mut game);

  data.items = items;
  data.world_rules = rules;
  data.state_machines = state_machines;

  let bag: ObjectId = game
    .world
    .objects
    .create(
      record(String::from("bag"), "bag", Vec3::new(0.0, 0.0, 1.5)),
      Some(*SPAWN_LEVEL),
    )
    .expect("an id for the bag");
  let patient: ObjectId = add_shooter(&mut game);

  game
    .world
    .objects
    .set_creature(player_id(), ObjectCreature { health: 1.0 });
  assert!(game.world.objects.transfer(scanner, Some(bag), 0));

  for (name, subject) in [
    ("carrier", player_id()),
    ("carrier", bag),
    ("visitor", player_id()),
    ("visitor", patient),
    ("patient", player_id()),
    ("patient", patient),
  ] {
    let definitions = &game.static_data.state_machines;
    let id = definitions.find_instance(name, Some(subject)).expect("declared");

    game
      .progress
      .state_machines
      .request(definitions, id, None)
      .expect("a state");
  }

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, game);
  let get = |stepper: &LoopStepper<GameState>, name: &str, subject: ObjectId| -> String {
    let game: &GameState = stepper.get_state();
    let id = game
      .static_data
      .state_machines
      .find_instance(name, Some(subject))
      .expect("declared");

    game.progress.state_machines.get(id).expect("it runs").state.clone()
  };
  let count = |stepper: &LoopStepper<GameState>| [player_id(), bag].map(|subject| get(stepper, "carrier", subject));

  step(&mut stepper, 3);
  assert_eq!(count(&stepper), ["empty", "full"]);
  stepper
    .step([give(InventoryCommand::Take { item: bag.get_raw() })])
    .expect("a step");
  step(&mut stepper, 1);
  assert_eq!(count(&stepper), ["full", "full"]);
  stepper
    .step([give(InventoryCommand::Take {
      item: scanner.get_raw(),
    })])
    .expect("a step");
  step(&mut stepper, 1);
  assert_eq!(count(&stepper), ["full", "empty"]);
  stepper
    .step([give(InventoryCommand::Put {
      holder: bag.get_raw(),
      item: scanner.get_raw(),
    })])
    .expect("a step");
  step(&mut stepper, 1);
  assert_eq!(count(&stepper), ["full", "full"]);

  let visit = |stepper: &LoopStepper<GameState>| [player_id(), patient].map(|subject| get(stepper, "visitor", subject));

  stepper.step([go(ZONE_AT)]).expect("a step");
  step(&mut stepper, 1);
  assert_eq!(visit(&stepper), ["inside", "outside"]);
  stepper.step([go(Vec3::ZERO)]).expect("a step");
  step(&mut stepper, 1);
  assert_eq!(visit(&stepper), ["outside", "outside"]);

  let tick: u64 = stepper.get_time().tick;

  stepper
    .restore(tick, |game| {
      assert!(game.world.objects.set_creature(patient, ObjectCreature { health: 0.0 }));

      Ok(())
    })
    .expect("a creature to die");
  step(&mut stepper, 2);
  assert_eq!(
    [player_id(), patient].map(|subject| get(&stepper, "patient", subject)),
    ["living", "dead"]
  );
}

#[test]
fn wakes_what_counts_the_items_of_a_holder_that_leaves_the_game() {
  let (mut game, scanner) = open();
  let GameDefinitions {
    facts, state_machines, ..
  } = read_definitions(
    "\
[entity.scanner]
item = scanner

[item.scanner]
type = miscellaneous
weight = 1
cost = 1

[fact.holder]
type = entity

[state_machine.quest]
initial = waiting
autostart = true
states.waiting.transitions.carried = { when.changed = holder, if = is_alive(holder), to = carried }
states.carried.transitions.lost = { if = not item_count(holder, scanner) > 0, to = lost }
states.lost.final = true
",
  );
  let data = static_data_mut(&mut game);

  data.facts = facts;
  data.state_machines = state_machines;

  let holder: ObjectId = add_shooter(&mut game);

  assert!(game.world.objects.transfer(scanner, Some(holder), 0));

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, game);

  step(&mut stepper, 2);
  stepper
    .step([set_fact("holder", Some(&holder.to_string()))])
    .expect("a step");
  step(&mut stepper, 3);
  assert_eq!(find_state(&stepper), "carried");

  let tick: u64 = stepper.get_time().tick;

  stepper
    .restore(tick, |game| {
      assert!(game.release(holder));

      Ok(())
    })
    .expect("a holder to release");
  step(&mut stepper, 2);
  assert_eq!(find_state(&stepper), "lost");
}

/// The event of an item removed names it, and one that was used up has left the game by then.
#[test]
fn a_fact_takes_no_item_that_has_left_the_game() {
  let (mut game, scanner) = open();
  let GameDefinitions { facts, rules, .. } = read_definitions(
    "\
[fact.dropped]
type = entity

[fact.heard]

[rule.item_removed]
when.event = item_removed
if = subject == actor
do.1 = { action = set_fact, fact = dropped, value = item }
do.2 = { action = set_fact, fact = heard }
",
  );
  let data = static_data_mut(&mut game);

  data.facts = facts;
  data.world_rules = rules;
  assert!(game.world.objects.transfer(scanner, Some(player_id()), 0));

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, game);

  step(&mut stepper, 2);

  let tick: u64 = stepper.get_time().tick;

  stepper
    .restore(tick, |game| {
      assert!(game.release(scanner));

      Ok(())
    })
    .expect("a scanner to release");
  step(&mut stepper, 2);

  let game: &GameState = stepper.get_state();
  let definitions = &game.static_data.facts;
  let values: FactValues<'_> = FactValues::new(definitions, &game.progress.facts);
  let get = |name: &str| values.get(definitions.find(name).expect("a fact")).cloned();

  assert_eq!(get("heard"), Some(FactValue::Boolean(true)));
  assert_eq!(get("dropped"), Some(FactValue::Entity(None)));
}

/// Opens a game in which the player holds the scanner, a fact names it, and a rule waits for it to be used up.
fn open_with_key_item() -> (GameState, ObjectId) {
  let (mut game, scanner) = open();
  let GameDefinitions {
    facts,
    items,
    rules,
    creatures,
    ..
  } = read_definitions(
    "\
[entity.scanner]
item = scanner

[item.scanner]
type = miscellaneous
weight = 1
cost = 1

[entity.bread]
item = bread

[item.bread]
type = consumable
weight = 0.3
cost = 1

[loadout.prisoner]
items.bread = { item = bread }

[fact.key_item]
type = entity

[fact.is_used]

[rule.used]
when.event = item_removed
if = item == key_item
do.1 = { action = set_fact, fact = is_used }
",
  );
  let data = static_data_mut(&mut game);

  data.facts = facts;
  data.items = items;
  data.world_rules = rules;
  data.inventory.loadouts = creatures.loadouts;
  assert!(game.world.objects.transfer(scanner, Some(player_id()), 0));

  (game, scanner)
}

/// Returns the values of `is_used` and `key_item`.
fn get_key_facts(stepper: &LoopStepper<GameState>) -> [Option<FactValue>; 2] {
  let game: &GameState = stepper.get_state();
  let definitions = &game.static_data.facts;

  ["is_used", "key_item"].map(|name| {
    FactValues::new(definitions, &game.progress.facts)
      .get(definitions.find(name).expect("a fact"))
      .cloned()
  })
}

/// The fact still names the item as the logic hears that it is gone, and nothing from then on.
#[test]
fn a_rule_knows_the_item_that_left_the_game_by_the_fact_that_held_it() {
  let (game, scanner) = open_with_key_item();
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, game);

  stepper
    .step([set_fact("key_item", Some(&scanner.to_string()))])
    .expect("a step");
  step(&mut stepper, 1);

  let tick: u64 = stepper.get_time().tick;

  stepper
    .restore(tick, |game| {
      assert!(game.release(scanner));

      Ok(())
    })
    .expect("a scanner to release");
  step(&mut stepper, 1);
  assert_eq!(
    get_key_facts(&stepper),
    [Some(FactValue::Boolean(true)), Some(FactValue::Entity(None))]
  );
}

/// A handler uses the item up after the step has taken its events, so the next one tells of it.
#[test]
fn a_rule_knows_an_item_that_a_handler_of_the_step_before_used_up() {
  let (mut game, scanner) = open_with_key_item();
  let lying: ObjectRecord = record(String::from("other"), "scanner", Vec3::new(0.0, 0.0, 1.5));
  let other: ObjectId = game
    .world
    .objects
    .create(lying, Some(*SPAWN_LEVEL))
    .expect("an id for the other");
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, game);

  stepper
    .step([set_fact("key_item", Some(&scanner.to_string()))])
    .expect("a step");
  step(&mut stepper, 1);

  let tick: u64 = stepper.get_time().tick;

  stepper
    .restore(tick, |game| {
      let strip: GiveLoadoutAction = GiveLoadoutAction {
        loadout: DefinitionReference::parse("prisoner").expect("a name"),
        is_replacing: true,
      };

      let mut module: ScriptModule = ScriptModule::new("test");

      module.add_handler(
        "strip",
        "item_added",
        Arc::new(move |api: &mut GameObjectApi<'_>, player: ObjectId, _: &ScriptEvent| {
          strip.run(api, player).expect("a loadout");

          Ok(())
        }),
      );
      game.hooks = ResolvedHooks::resolve(&[module]).expect("the script's hooks");

      Ok(())
    })
    .expect("a handler");
  stepper
    .step([give(InventoryCommand::Take { item: other.get_raw() })])
    .expect("a step");
  assert!(
    !stepper.get_state().world.objects.get_records().contains(scanner),
    "the handler used it up"
  );
  assert_eq!(
    get_key_facts(&stepper),
    [Some(FactValue::Boolean(false)), Some(FactValue::Entity(Some(scanner)))]
  );
  step(&mut stepper, 1);
  assert_eq!(
    get_key_facts(&stepper),
    [Some(FactValue::Boolean(true)), Some(FactValue::Entity(None))]
  );
}

/// Returns the state of the quest.
fn find_state(stepper: &LoopStepper<GameState>) -> String {
  let state_machines = &stepper.get_state().progress.state_machines;

  state_machines
    .iter()
    .map(|row| row.state.clone())
    .next()
    .expect("a quest that runs")
}

#[test]
fn a_rule_swaps_the_players_items_for_a_loadout() {
  let GameDefinitions {
    items,
    rules,
    creatures,
    ..
  } = read_definitions(
    "\
[entity.scanner]
item = scanner

[item.scanner]
type = miscellaneous
weight = 1
cost = 1

[entity.bread]
item = bread

[item.bread]
type = consumable
weight = 0.3
cost = 1

[loadout.prisoner]
items.bread = { item = bread, count = 2 }

[rule.captured]
when.event = volume_entered
if = subject == actor
do.1 = { action = give_loadout, entity = subject, loadout = prisoner, is_replacing = true }
",
  );
  let (mut game, scanner) = open();
  let data = static_data_mut(&mut game);

  data.items = items;
  data.world_rules = rules;
  data.state_machines = Arc::default();
  data.inventory.loadouts = creatures.loadouts;

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, game);

  stepper
    .step([give(InventoryCommand::Take {
      item: scanner.get_raw(),
    })])
    .expect("a step");
  stepper.step([go(ZONE_AT)]).expect("a step");
  step(&mut stepper, 3);

  let objects = &stepper.get_state().world.objects;
  let held: Vec<&str> = objects
    .get_children(player_id())
    .iter()
    .filter_map(|id| objects.get_records().get(*id))
    .map(|record| record.entity.as_str())
    .collect();

  assert_eq!(held, ["bread", "bread"]);
  assert!(!objects.get_records().contains(scanner), "the scanner is released");
}
