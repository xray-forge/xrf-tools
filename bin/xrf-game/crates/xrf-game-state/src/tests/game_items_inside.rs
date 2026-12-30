//! Items inside items in a whole game: the use key on a bag, the reads of the windows that show one, and a save.

use xrf_game_inventory::InventoryCommand;
use xrf_game_loop::LoopModelRead;
use xrf_game_objects::{EntityName, ObjectCreature, ObjectId};
use xrf_math::glam::Vec3;

use crate::fixtures::definition_fixtures::read_definitions;
use crate::fixtures::fixture_states::{
  LEVEL, edit_inventory, player_control, player_id, record, state, static_data_mut,
};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::model::inventory::game_inventory_model::GameInventoryModel;
use crate::model::inventory::game_inventory_model_read::GameInventoryModelRead;
use crate::model::search::game_search_model::GameSearchModel;
use crate::model::search::game_search_model_read::GameSearchModelRead;
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;

const BAG: &str = "\
[equip_type.medical]

[slot.pouch]
order = 300
takes = medical
is_quick_access = true

[entity.bag]
item = bag

[item.bag]
type = miscellaneous
weight = 1
cost = 1
slots.pouch = 1
container.max_weight = 5

[entity.medkit]
item = medkit

[item.medkit]
type = miscellaneous
weight = 0.5
cost = 1
equip_types = medical
";

/// Creates a game of the bag and the medkit, with its player alive and online.
fn game() -> GameState {
  let GameDefinitions { items, slots, .. } = read_definitions(BAG);
  let mut game: GameState = state();
  let data = static_data_mut(&mut game);

  data.items = items;
  data.inventory.slots = slots;
  game
    .world
    .objects
    .set_creature(player_id(), ObjectCreature { health: 1.0 });
  game.world.objects.bring_online(player_id(), 0);

  game
}

/// Gives the player of `game` a bag and two medkits.
fn give_bag(game: &mut GameState) -> [ObjectId; 3] {
  let (mut inventory, objects) = edit_inventory(game);

  ["bag", "medkit", "medkit"].map(|entity| {
    inventory
      .give(objects, player_id(), &EntityName::new(entity))
      .expect("given")
  })
}

fn put(holder: ObjectId, item: ObjectId) -> GameCommand {
  player_control(GameControl::Inventory(InventoryCommand::Put {
    holder: holder.get_raw(),
    item: item.get_raw(),
  }))
}

#[test]
fn the_use_key_takes_a_bag_off_the_ground_with_what_is_in_it_and_opens_no_search() {
  let (mut stepper, [bag, medkit]): (SyncTestStepper, [ObjectId; 2]) = SyncTestStepper::new_with(|| {
    let mut game: GameState = game();
    let [bag, medkit] = ["bag", "medkit"].map(|entity| {
      let id: ObjectId = game
        .world
        .objects
        .create(
          record(String::from(entity), entity, Vec3::new(0.1, 0.0, 1.8)),
          Some(*LEVEL),
        )
        .expect("an id");

      game.world.objects.bring_online(id, 0);

      id
    });

    assert!(game.world.objects.transfer(medkit, Some(bag), 0));

    (game, [bag, medkit])
  });
  let events: Vec<GameEvent> = stepper.step([player_control(GameControl::Use)]);
  let game: &GameState = stepper.get_state();

  assert_eq!(game.world.objects.get_parent(bag), Some(player_id()));
  assert_eq!(game.world.objects.get_parent(medkit), Some(bag));
  assert!(
    !events.iter().any(|event| matches!(event, GameEvent::Search(_))),
    "{events:?}"
  );
}

#[test]
fn the_windows_show_what_is_in_a_bag_as_it_changes_and_a_save_keeps_it_in_place() {
  let (mut stepper, [bag, pouched, loose]): (SyncTestStepper, [ObjectId; 3]) = SyncTestStepper::new_with(|| {
    let mut game: GameState = game();
    let given: [ObjectId; 3] = give_bag(&mut game);

    (game, given)
  });
  let carried: GameInventoryModelRead = GameInventoryModelRead { owner: player_id() };
  let inside: GameInventoryModelRead = GameInventoryModelRead { owner: bag };
  let search: GameSearchModelRead = GameSearchModelRead {
    owner: player_id(),
    holder: bag,
  };
  let read_keys = |game: &GameState| (carried.find_key(game), search.find_key(game));
  let before = read_keys(stepper.get_state());

  // The stepper plays a game beside this one that is saved and loaded at each step, and compares the two.
  stepper.step([put(bag, pouched)]);

  let after = read_keys(stepper.get_state());

  assert!(
    before.0 != after.0 && before.1 != after.1,
    "both windows are built anew"
  );
  stepper.step([put(bag, loose)]);

  let game: &GameState = stepper.get_state();
  let list = |model: &GameInventoryModel| -> Vec<(ObjectId, Option<String>, Option<usize>)> {
    model
      .items
      .iter()
      .map(|item| (item.id, item.place.clone(), item.contents))
      .collect()
  };
  let pouch: Option<String> = Some(String::from("pouch"));
  let model: GameInventoryModel = inside.build(game);

  assert_eq!(list(&model), [(pouched, pouch.clone(), None), (loose, None, None)]);
  assert_eq!((model.weight_kg, model.max_weight_kg), (0.5, 5.0));
  assert_eq!(
    list(&carried.build(game)),
    [(pouched, pouch, None), (bag, Some(String::from("pack")), Some(2))]
  );

  let searched: GameSearchModel = search.build(game).expect("the bag is open");

  assert!(searched.is_own);
  assert_eq!(searched.path, [bag, player_id()]);
  assert_eq!(
    searched.items.iter().map(|item| item.id).collect::<Vec<_>>(),
    [pouched, loose]
  );
}
