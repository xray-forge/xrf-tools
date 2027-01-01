//! Searching boxes and bodies: the search model, its window and the commands of clicks.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use xrf_game_inventory::{Inventory, InventoryCommand};
use xrf_game_loop::LoopModelRead;
use xrf_game_objects::{EntityName, ObjectBox, ObjectCreature, ObjectId, ObjectRegistry};
use xrf_game_state::fixtures::fixture_states::player_id;
use xrf_game_state::{GameControl, GameInventoryModel, GameItemModel, GameSearchModel, GameSearchModelRead, GameState};
use xrf_game_ui::{UiSearch, UiSearchAction};
use xrf_math::glam::Vec3;

use crate::screen::game_player_request::GamePlayerRequest;
use crate::screen::game_search_window::GameSearchWindow;
use crate::tests::fixtures::{RIFLE, armed_game, create, inventory_box, rifle_in};

fn stalker(game: &mut GameState, health: f32, ahead: f32) -> ObjectId {
  let id: ObjectId = create(game, "stalker", ahead);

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
      entity: EntityName::new(RIFLE),
      place: None,
      weight_kg: 0.0,
      contents: None,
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
    path: vec![ObjectId::of_index(3)],
    is_own: false,
  };
  let carried: GameInventoryModel = GameInventoryModel {
    items: vec![item(13, Some("pack"))],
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
      GamePlayerRequest::Control(GameControl::Inventory(command)),
      "{action:?}"
    );
  }

  assert_eq!(
    GameSearchWindow::read(UiSearchAction::Close, ObjectId::of_index(3)),
    GamePlayerRequest::Close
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
      path: vec![ObjectId::of_index(3)],
      is_own: false,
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

#[test]
fn a_players_own_bag_takes_what_is_kept_and_neither_itself_nor_what_it_has() {
  let bag = |id: u64| GameItemModel {
    contents: Some(2),
    ..item(id, Some("back"))
  };
  let window: UiSearch = GameSearchWindow::create(
    &GameSearchModel {
      name: String::from("bag"),
      position: Vec3::Z,
      items: vec![item(12, Some("pouch"))],
      path: vec![ObjectId::of_index(20), ObjectId::of_index(21), player_id()],
      is_own: true,
    },
    &GameInventoryModel {
      items: vec![
        bag(20),
        bag(21),
        // What is in the pouch is ready, so the player's own list has it too.
        item(12, Some("pouch")),
        GameItemModel {
          is_kept: true,
          ..item(13, Some("pack"))
        },
      ],
      ..GameInventoryModel::default()
    },
  );

  assert_eq!(
    window
      .carried
      .iter()
      .map(|item| (item.id, item.is_movable, item.contents))
      .collect::<Vec<_>>(),
    [(20, false, None), (21, false, Some(2)), (13, true, None)]
  );
  assert_eq!(
    GameSearchWindow::read(UiSearchAction::Open { item: 21 }, ObjectId::of_index(20)),
    GamePlayerRequest::Open(21)
  );
}

fn item(id: u64, place: Option<&str>) -> GameItemModel {
  GameItemModel {
    id: ObjectId::of_raw(id).expect("an id"),
    entity: EntityName::new(RIFLE),
    place: place.map(String::from),
    weight_kg: 0.5,
    contents: None,
    uses_left: None,
    is_kept: false,
  }
}
