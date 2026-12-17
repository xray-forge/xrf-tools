//! Searching boxes and bodies: what the search read offers, and the search window and what its clicks ask.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use xrf_game_inventory::{Inventory, InventoryCommand, ItemPlace};
use xrf_game_loop::LoopModelRead;
use xrf_game_objects::{ObjectBox, ObjectCreature, ObjectId, ObjectRegistry};
use xrf_game_state::fixtures::fixture_states::player_id;
use xrf_game_state::{GameControl, GameInventoryModel, GameItemModel, GameSearchModel, GameSearchModelRead, GameState};
use xrf_game_ui::{UiSearch, UiSearchAction};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::screen::game_player_ask::GamePlayerAsk;
use crate::screen::game_search_window::GameSearchWindow;
use crate::tests::fixtures::{RIFLE, armed_game, create, inventory_box, rifle_in};

/// Creates a stalker of `health` `ahead` metres along +Z.
fn stalker(game: &mut GameState, health: f32, ahead: f32) -> ObjectId {
  let id: ObjectId = create(game, ("stalker", ClsId::AiStlS), ahead);

  game.world.objects.set_creature(id, ObjectCreature { health });

  id
}

#[test]
fn offers_open_boxes_and_dead_bodies_within_reach_with_what_they_hold() {
  let mut game: GameState = armed_game();
  let open: ObjectId = inventory_box(&mut game, ObjectBox::default(), 1.0);
  let closed: ObjectId = inventory_box(
    &mut game,
    ObjectBox {
      is_closed: true,
      ..ObjectBox::default()
    },
    1.0,
  );
  let dead: ObjectId = stalker(&mut game, 0.0, 2.0);
  let living: ObjectId = stalker(&mut game, 1.0, 2.0);
  let far: ObjectId = stalker(&mut game, 0.0, Inventory::SEARCH_REACH + 1.0);
  let boxed: ObjectId = rifle_in(&mut game, open);

  rifle_in(&mut game, closed);
  rifle_in(&mut game, living);

  let search = |holder: ObjectId| -> Option<GameSearchModel> {
    GameSearchModelRead {
      owner: player_id(),
      holder,
    }
    .build(&game)
  };
  let offered: Vec<ObjectId> = [open, closed, dead, living, far]
    .into_iter()
    .filter(|holder| search(*holder).is_some())
    .collect();

  assert_eq!(
    offered,
    [open, dead],
    "neither closed, living nor out of reach: {closed:?} {living:?} {far:?}"
  );
  assert_eq!(
    search(open).map(|searched| searched.items),
    Some(vec![GameItemModel {
      id: boxed,
      section: String::from(RIFLE),
      place: None,
      weight_kg: 0.0,
      uses_left: None,
      is_kept: false,
    }]),
    "a box keeps its items in no place"
  );
}

#[test]
fn offers_a_holder_without_asking_the_search_guard_which_is_asked_as_an_item_moves() {
  let mut game: GameState = armed_game();
  let open: ObjectId = inventory_box(&mut game, ObjectBox::default(), 1.0);
  let asked: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
  let counted: Arc<AtomicUsize> = Arc::clone(&asked);

  game
    .hooks
    .inventory
    .before_search
    .replace(Arc::new(move |_: &ObjectRegistry, _: ObjectId, _: ObjectId| {
      counted.fetch_add(1, Ordering::Relaxed);

      false
    }));

  let searched: Option<GameSearchModel> = GameSearchModelRead {
    owner: player_id(),
    holder: open,
  }
  .build(&game);

  assert!(searched.is_some(), "a guard refuses moves, not the offer");
  assert_eq!(
    asked.load(Ordering::Relaxed),
    0,
    "a guard is asked before an action alone"
  );
}

#[test]
fn shows_both_sides_and_turns_each_click_into_a_search_of_its_holder() {
  let searched: GameSearchModel = GameSearchModel {
    name: String::from("box"),
    position: Vec3::Z,
    items: vec![item(12, None), item(14, None)],
  };
  let carried: GameInventoryModel = GameInventoryModel {
    items: vec![item(13, Some(ItemPlace::Ruck))],
    weight_kg: 0.5,
    max_weight_kg: 50.0,
    ..GameInventoryModel::default()
  };
  let window: UiSearch = GameSearchWindow::create(&searched, &carried);

  assert_eq!(window.title, "box");
  assert_eq!(window.weight, "0.5 of 50.0 kg");
  assert_eq!(window.carried.iter().map(|item| item.id).collect::<Vec<_>>(), [13]);
  assert_eq!(window.searched.iter().map(|item| item.id).collect::<Vec<_>>(), [12, 14]);

  for (action, command) in [
    (UiSearchAction::Take { item: 14 }, InventoryCommand::Take { item: 14 }),
    (UiSearchAction::TakeAll, InventoryCommand::TakeAll { holder: 3 }),
    (
      UiSearchAction::Put { item: 13 },
      InventoryCommand::Put { holder: 3, item: 13 },
    ),
  ] {
    assert_eq!(
      GameSearchWindow::read(action, ObjectId::of_index(3)),
      GamePlayerAsk::Control(GameControl::Inventory(command)),
      "{action:?}"
    );
  }

  assert_eq!(
    GameSearchWindow::read(UiSearchAction::Close, ObjectId::of_index(3)),
    GamePlayerAsk::Close
  );
}

#[test]
fn offers_to_take_a_kept_item_and_never_to_put_one() {
  let kept = |id: u64| GameItemModel {
    is_kept: true,
    ..item(id, None)
  };
  let window: UiSearch = GameSearchWindow::create(
    &GameSearchModel {
      name: String::from("box"),
      position: Vec3::Z,
      items: vec![kept(12)],
    },
    &GameInventoryModel {
      items: vec![kept(13), item(14, None)],
      ..GameInventoryModel::default()
    },
  );

  assert!(window.searched[0].is_movable);
  assert!(!window.carried[0].is_movable);
  assert!(window.carried[1].is_movable);
}

fn item(id: u64, place: Option<ItemPlace>) -> GameItemModel {
  GameItemModel {
    id: ObjectId::of_raw(id).expect("an id"),
    section: String::from(RIFLE),
    place,
    weight_kg: 0.5,
    uses_left: None,
    is_kept: false,
  }
}
