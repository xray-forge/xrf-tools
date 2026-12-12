//! Searching boxes and bodies: what the frame offers, the loot screen's close rule, the use key's pick of a holder, and
//! the window's commands.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use xrf_game_inventory::{Inventory, InventoryCommand, InventoryConfig, ItemConfig, ItemConfigs, ItemPlace};
use xrf_game_loop::{LoopFrame, LoopState};
use xrf_game_objects::{ObjectBox, ObjectCreature, ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry};
use xrf_game_ui::{UiLoot, UiLootAction};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_inventory_ask::GameInventoryAsk;
use crate::input::game_inventory_input::GameInventoryInput;
use crate::input::game_look_target::GameLookTarget;
use crate::screen::game_loot_window::GameLootWindow;
use crate::screen::game_screen::GameScreen;
use crate::state::game_frame::GameFrame;
use crate::state::game_inventory_frame::GameInventoryFrame;
use crate::state::game_item_frame::GameItemFrame;
use crate::state::game_loot_frame::GameLootFrame;
use crate::state::game_state::GameState;
use crate::tests::fixtures::{latest_frame, player_id, record, state};

/// A rifle for slot 3.
const RIFLE: &str = "wpn_test";

/// The test game knowing `RIFLE`, its player alive and online; stalker 0, standing on the player, alive.
fn game() -> GameState {
  let mut game: GameState = state();
  let rifle: ItemConfig = ItemConfig {
    slot: Some(InventoryConfig::RIFLE_SLOT),
    ..ItemConfig::default()
  };

  game.static_data.items = Arc::new(ItemConfigs::new([(String::from(RIFLE), ClsId::WpAk74, rifle)]));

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
  let far: ObjectId = stalker(&mut game, 0.0, Inventory::LOOT_REACH + 1.0);
  let boxed: ObjectId = rifle_in(&mut game, open);

  rifle_in(&mut game, closed);
  rifle_in(&mut game, living);

  let frame: GameFrame = game.get_frame();
  let offered: Vec<ObjectId> = frame.loot.iter().map(|loot| loot.holder).collect();

  assert_eq!(
    offered,
    [open, dead],
    "neither closed, living nor out of reach: {closed:?} {living:?} {far:?}"
  );
  assert_eq!(
    frame.find_loot(open).map(|loot| &loot.items[..]),
    Some(
      &[GameItemFrame {
        id: boxed,
        section: String::from(RIFLE),
        place: None,
        weight_kg: 0.0,
        uses_left: None,
      }][..]
    ),
    "a box keeps its items in no place"
  );
}

#[test]
fn offers_a_holder_without_asking_the_loot_guard_which_is_asked_as_an_item_moves() {
  let mut game: GameState = game();
  let open: ObjectId = inventory_box(&mut game, ObjectBox::default(), 1.0);
  let asked: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
  let counted: Arc<AtomicUsize> = Arc::clone(&asked);

  game
    .hooks
    .inventory
    .before_loot
    .replace(Arc::new(move |_: &ObjectRegistry, _: ObjectId, _: ObjectId| {
      counted.fetch_add(1, Ordering::Relaxed);

      false
    }));

  let frame: GameFrame = game.get_frame();

  assert!(frame.find_loot(open).is_some(), "a guard refuses moves, not the offer");
  assert_eq!(
    asked.load(Ordering::Relaxed),
    0,
    "a guard is asked before an action alone"
  );
}

#[test]
fn keeps_a_loot_screen_open_only_while_the_frame_offers_its_holder() {
  let LoopFrame { state: frame, .. } = latest_frame(1);
  let holder: ObjectId = ObjectId::of_index(3);
  let offering: GameFrame = GameFrame {
    loot: vec![loot(holder, Vec3::Z)],
    ..frame.clone()
  };

  assert!(GameScreen::Loot { holder }.is_open_over(&offering));
  assert!(!GameScreen::Loot { holder }.is_open_over(&frame));
  assert!(GameScreen::Inventory.is_open_over(&frame));
}

#[test]
fn the_use_key_searches_the_holder_looked_at_and_takes_the_item_nearer_the_ray() {
  let LoopFrame { state: frame, .. } = latest_frame(1);
  let holder: ObjectId = ObjectId::of_index(3);
  // The fixture's eye sits at the origin looking along +Z.
  let ahead: GameFrame = GameFrame {
    loot: vec![loot(holder, Vec3::new(0.0, 0.0, 2.5))],
    poses: Vec::new(),
    ..frame
  };

  assert_eq!(
    GameInventoryInput::find_looked_at(&ahead),
    Some(GameLookTarget::Holder(holder))
  );
  assert_eq!(
    GameInventoryInput::read(GameBindingPress::Use, &ahead),
    Some(GameInventoryAsk::Open(GameScreen::Loot { holder })),
    "a search, not a take"
  );

  let aside: GameFrame = GameFrame {
    loot: vec![loot(holder, Vec3::new(2.0, 0.0, 2.5))],
    ..ahead
  };

  assert_eq!(
    GameInventoryInput::find_looked_at(&aside),
    None,
    "two metres off the ray"
  );
}

#[test]
fn turns_the_windows_clicks_into_searches_of_its_holder() {
  let holder: ObjectId = ObjectId::of_index(3);
  let searched: GameLootFrame = GameLootFrame {
    items: vec![item(12, None), item(14, None)],
    ..loot(holder, Vec3::Z)
  };
  let carried: GameInventoryFrame = GameInventoryFrame {
    items: vec![item(13, Some(ItemPlace::Ruck))],
    weight_kg: 0.5,
    max_weight_kg: 50.0,
    ..GameInventoryFrame::default()
  };
  let window: UiLoot = GameLootWindow::create(&searched, &carried);
  let read = |action: UiLootAction| GameLootWindow::read(action, &searched, 7);
  let take = |item: u64| InventoryCommand::TakeFrom {
    owner: 7,
    holder: 3,
    item,
  };

  assert_eq!(window.title, "box");
  assert_eq!(window.weight, "0.5 of 50.0 kg");
  assert_eq!(window.carried.iter().map(|item| item.id).collect::<Vec<_>>(), [13]);
  assert_eq!(window.searched.iter().map(|item| item.id).collect::<Vec<_>>(), [12, 14]);
  assert_eq!(read(UiLootAction::Take { item: 14 }), [take(14)]);
  assert_eq!(read(UiLootAction::TakeAll), [take(12), take(14)]);
  assert_eq!(
    read(UiLootAction::Put { item: 13 }),
    [InventoryCommand::PutInto {
      owner: 7,
      holder: 3,
      item: 13
    }]
  );
  assert!(read(UiLootAction::Close).is_empty());
}

fn loot(holder: ObjectId, position: Vec3) -> GameLootFrame {
  GameLootFrame {
    holder,
    name: String::from("box"),
    position,
    items: Vec::new(),
  }
}

fn item(id: u64, place: Option<ItemPlace>) -> GameItemFrame {
  GameItemFrame {
    id: ObjectId::of_raw(id).expect("an id"),
    section: String::from(RIFLE),
    place,
    weight_kg: 0.5,
    uses_left: None,
  }
}
