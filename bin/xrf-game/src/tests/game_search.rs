//! Searching boxes and bodies: what the search read offers, the search screen's close rule, the use key and the search
//! its use tells opening the window, and the window's commands.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use xrf_game_inventory::{
  HolderSearch, Inventory, InventoryCommand, InventoryConfig, ItemConfig, ItemConfigs, ItemPlace,
};
use xrf_game_loop::{LoopModel, LoopModelRead};
use xrf_game_objects::{ObjectBox, ObjectCreature, ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry};
use xrf_game_state::fixtures::fixture_states::{player_id, record, state, static_data_mut};
use xrf_game_state::{
  GameControl, GameEvent, GameInventoryModel, GameItemModel, GameSearchModel, GameSearchModelRead, GameState,
};
use xrf_game_ui::{UiSearch, UiSearchAction};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_inventory_ask::GameInventoryAsk;
use crate::input::game_inventory_input::GameInventoryInput;
use crate::screen::game_screen::GameScreen;
use crate::screen::game_search_window::GameSearchWindow;

/// A rifle for slot 3.
const RIFLE: &str = "wpn_test";

/// The test game knowing `RIFLE`, its player alive and online; stalker 0, standing on the player, alive.
fn game() -> GameState {
  let mut game: GameState = state();
  let rifle: ItemConfig = ItemConfig {
    slot: Some(InventoryConfig::RIFLE_SLOT),
    ..ItemConfig::default()
  };

  static_data_mut(&mut game).items = Arc::new(ItemConfigs::new([(String::from(RIFLE), ClsId::WpAk74, rifle)]));

  let objects: &mut ObjectRegistry = &mut game.world.objects;

  objects.set_creature(player_id(), ObjectCreature { health: 1.0 });
  objects.set_creature(ObjectId::of_index(0), ObjectCreature { health: 1.0 });
  objects.bring_online(player_id(), 0);

  game
}

/// Creates an online object of `section` and `class` `ahead` metres along +Z of the player, on its level.
fn create(game: &mut GameState, (section, class): (&str, ClsId), ahead: f32) -> ObjectId {
  let objects: &mut ObjectRegistry = &mut game.world.objects;
  let standing: ObjectPlace = objects.get_place(player_id()).expect("the player stands somewhere");
  let id: ObjectId = objects
    .create(
      ObjectRecord {
        section: String::from(section),
        ..record(
          String::from("holder"),
          class,
          standing.position + Vec3::Z * ahead,
          ObjectRecord::NO_SPAWN_ID,
        )
      },
      standing.level,
    )
    .expect("an id");

  objects.bring_online(id, 0);

  id
}

/// Creates a rifle and hands it to `holder`.
fn rifle_in(game: &mut GameState, holder: ObjectId) -> ObjectId {
  let rifle: ObjectId = create(game, (RIFLE, ClsId::WpAk74), 0.0);

  game.world.objects.transfer(rifle, Some(holder), 0);

  rifle
}

/// Creates a stalker of `health` `ahead` metres along +Z.
fn stalker(game: &mut GameState, health: f32, ahead: f32) -> ObjectId {
  let id: ObjectId = create(game, ("stalker", ClsId::AiStlS), ahead);

  game.world.objects.set_creature(id, ObjectCreature { health });

  id
}

/// Creates an inventory box with `row` `ahead` metres along +Z.
fn inventory_box(game: &mut GameState, row: ObjectBox, ahead: f32) -> ObjectId {
  let id: ObjectId = create(game, ("inventory_box", ClsId::SInvBox), ahead);

  game.world.objects.set_box(id, row);

  id
}

#[test]
fn offers_open_boxes_and_dead_bodies_within_reach_with_what_they_hold() {
  let mut game: GameState = game();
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
    }]),
    "a box keeps its items in no place"
  );
}

#[test]
fn offers_a_holder_without_asking_the_search_guard_which_is_asked_as_an_item_moves() {
  let mut game: GameState = game();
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
fn keeps_a_search_screen_open_until_its_read_refuses_the_holder() {
  let holder: ObjectId = ObjectId::of_index(3);
  let latest = |model: Option<GameSearchModel>| LoopModel { tick: 1, model };
  let screen: GameScreen = GameScreen::Search { holder };

  assert!(screen.is_open_over(Some(&latest(Some(searchable(holder, Vec3::Z))))));
  assert!(!screen.is_open_over(Some(&latest(None))));
  assert!(screen.is_open_over(None), "open until the loop took its subscription");
  assert!(GameScreen::Inventory.is_open_over(None));
}

#[test]
fn the_use_key_reads_to_use_and_the_players_search_opens_its_window() {
  let holder: ObjectId = ObjectId::of_index(3);
  let other: ObjectId = ObjectId::of_index(0);
  let told = |owner: ObjectId| GameEvent::Search(HolderSearch { owner, holder });

  assert_eq!(
    GameInventoryInput::read(GameBindingPress::Use, None),
    Some(GameInventoryAsk::Control(GameControl::Use)),
    "a use for the loop to resolve, not a search opened here"
  );
  assert_eq!(
    GameScreen::find_opened(&told(player_id()), player_id()),
    Some(GameScreen::Search { holder })
  );
  assert_eq!(
    GameScreen::find_opened(&told(other), player_id()),
    None,
    "another creature's search opens nothing"
  );
}

#[test]
fn turns_the_windows_clicks_into_searches_of_its_holder() {
  let holder: ObjectId = ObjectId::of_index(3);
  let searched: GameSearchModel = GameSearchModel {
    items: vec![item(12, None), item(14, None)],
    ..searchable(holder, Vec3::Z)
  };
  let carried: GameInventoryModel = GameInventoryModel {
    items: vec![item(13, Some(ItemPlace::Ruck))],
    weight_kg: 0.5,
    max_weight_kg: 50.0,
    ..GameInventoryModel::default()
  };
  let window: UiSearch = GameSearchWindow::create(&searched, &carried);
  let read = |action: UiSearchAction| GameSearchWindow::read(action, &searched);
  let take = |item: u64| InventoryCommand::Take { item };

  assert_eq!(window.title, "box");
  assert_eq!(window.weight, "0.5 of 50.0 kg");
  assert_eq!(window.carried.iter().map(|item| item.id).collect::<Vec<_>>(), [13]);
  assert_eq!(window.searched.iter().map(|item| item.id).collect::<Vec<_>>(), [12, 14]);
  assert_eq!(read(UiSearchAction::Take { item: 14 }), [take(14)]);
  assert_eq!(read(UiSearchAction::TakeAll), [take(12), take(14)]);
  assert_eq!(
    read(UiSearchAction::Put { item: 13 }),
    [InventoryCommand::Put { holder: 3, item: 13 }]
  );
  assert!(read(UiSearchAction::Close).is_empty());
}

fn searchable(holder: ObjectId, position: Vec3) -> GameSearchModel {
  GameSearchModel {
    holder,
    name: String::from("box"),
    position,
    items: Vec::new(),
  }
}

fn item(id: u64, place: Option<ItemPlace>) -> GameItemModel {
  GameItemModel {
    id: ObjectId::of_raw(id).expect("an id"),
    section: String::from(RIFLE),
    place,
    weight_kg: 0.5,
    uses_left: None,
  }
}
