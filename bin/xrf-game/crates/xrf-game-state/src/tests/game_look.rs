//! What the player looks at, which the use key acts on: the crosshair's holder first, by bone shapes or a ball, then
//! the item nearest the view ray, each hidden by a solid face; and the use itself, resolved in the tick it lands at.
//! The fixture's eye sits at the origin looking along `+z`.

use std::sync::Arc;
use std::time::Duration;

use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_inventory::{HolderSearch, InventoryCommand, ItemDefinition, ItemDefinitions};
use xrf_game_loop::{LoopState, LoopTime};
use xrf_game_objects::{ObjectBox, ObjectCreature, ObjectId, ObjectRecord, ObjectRegistry, ObjectVisual};
use xrf_gamemtl::GameMtlFile;
use xrf_level::{LevelCformFace, LevelCformGeometry};
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_physics::{PhysicsLevel, PhysicsWorld};
use xrf_spawn::ClsId;

use crate::fixtures::fixture_states::{LEVEL, player_control, player_id, record, state_in, static_data_mut};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::phase::simulate_system::SimulateSystem;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_event::GameEvent;
use crate::state::game_look_target::GameLookTarget;
use crate::state::game_state::GameState;
use crate::state::game_system::GameSystem;

/// A takeable item section, a rifle.
const ITEM: &str = "wpn_test";

/// The test game over `physics`'s level knowing `ITEM`, its player alive.
fn game_in(physics: PhysicsWorld) -> GameState {
  let mut game: GameState = state_in(physics);

  static_data_mut(&mut game).items = Arc::new(ItemDefinitions::new([(
    String::from(ITEM),
    ItemDefinition::new(ClsId::WpAk74),
  )]));
  game
    .world
    .objects
    .set_creature(player_id(), ObjectCreature { health: 1.0 });
  game.world.objects.bring_online(player_id(), 0);

  game
}

fn game() -> GameState {
  game_in(PhysicsWorld::new().expect("a world"))
}

/// Creates an online object of `section` and `class` at `position`, facing nowhere, so a body's fixture box rides a
/// metre up and a metre along `+z` of it.
fn create(game: &mut GameState, section: &str, class: ClsId, position: Vec3) -> ObjectId {
  let objects: &mut ObjectRegistry = &mut game.world.objects;
  let id: ObjectId = objects
    .create(
      ObjectRecord {
        section: String::from(section),
        direction: Vec3::ZERO,
        ..record(String::from("object"), class, position, ObjectRecord::NO_SPAWN_ID)
      },
      Some(LEVEL),
    )
    .expect("an id");

  objects.bring_online(id, 0);

  id
}

fn item(game: &mut GameState, position: Vec3) -> ObjectId {
  create(game, ITEM, ClsId::WpAk74, position)
}

/// Creates a stalker of `health` wearing the fixture's skeleton at `position`, and gives it its body.
fn stalker(game: &mut GameState, health: f32, position: Vec3) -> ObjectId {
  let id: ObjectId = create(game, "stalker", ClsId::AiStlS, position);
  let mut events: Vec<GameEvent> = Vec::new();

  game.world.objects.set_creature(id, ObjectCreature { health });
  game
    .world
    .objects
    .set_visual(id, ObjectVisual::of_name(FixtureSkeletons::VISUAL).expect("a visual"));
  game.apply_deferred();
  game
    .step_system(
      GameSystem::Simulate(SimulateSystem::Body),
      &LoopTime {
        tick: 0,
        step: Duration::from_millis(10),
      },
      &mut events,
    )
    .expect("the bodies to step");

  id
}

/// Creates an open inventory box at `position`.
fn inventory_box(game: &mut GameState, position: Vec3) -> ObjectId {
  let id: ObjectId = create(game, "inventory_box", ClsId::SInvBox, position);

  game.world.objects.set_box(id, ObjectBox::default());

  id
}

/// A level of one solid wall across the way at `z`, 10 m wide and 6 m tall round the eye.
fn wall(z: f32) -> PhysicsWorld {
  let corner = |x: f32, y: f32| Vector3d { x, y, z };
  let face = |vertices: [u32; 3]| LevelCformFace {
    vertices,
    material: 0,
    is_shadow_suppressed: false,
    is_wallmark_suppressed: false,
    sector: 0,
  };
  let geometry: LevelCformGeometry = LevelCformGeometry::new(
    vec![
      corner(-5.0, -3.0),
      corner(-5.0, 3.0),
      corner(5.0, 3.0),
      corner(5.0, -3.0),
    ],
    vec![face([0, 2, 1]), face([0, 3, 2])],
  )
  .expect("a wall");
  let materials: GameMtlFile = GameMtlFile::new(Vec::new(), Vec::new());

  PhysicsWorld::with_level(&PhysicsLevel::of_cform(&geometry, &materials).expect("the wall")).expect("a world")
}

/// What the player looks at now, by the pick its use key acts on.
fn looked_at(game: &GameState) -> Option<GameLookTarget> {
  game.find_looked_at(player_id(), &game.find_searchable_holders(player_id()))
}

/// Returns the digest the game `create` makes comes to stepped one tick taking `command`.
fn digest_stepped(create: impl Fn() -> GameState, command: Option<GameCommand>) -> GameStateDigest {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(create);

  stepper.step(command);

  GameStateDigest::of(stepper.get_time().tick, stepper.get_state())
}

#[test]
fn takes_the_item_nearest_the_view_ray_within_reach() {
  let mut game: GameState = game();

  item(&mut game, Vec3::new(0.6, 0.0, 1.0));

  let near: ObjectId = item(&mut game, Vec3::new(0.1, 0.0, 1.8));

  item(&mut game, Vec3::new(0.0, 0.0, 2.5));
  item(&mut game, Vec3::new(0.0, 0.0, -0.5));

  assert_eq!(looked_at(&game), Some(GameLookTarget::Item(near)));
}

#[test]
fn skips_held_untakeable_and_far_off_ray_items() {
  let mut game: GameState = game();
  let held: ObjectId = item(&mut game, Vec3::new(0.0, 0.0, 1.0));

  game.world.objects.transfer(held, Some(player_id()), 0);
  create(&mut game, "crate", ClsId::WpAk74, Vec3::new(0.0, 0.0, 1.0));
  item(&mut game, Vec3::new(1.2, 0.0, 1.0));

  assert_eq!(looked_at(&game), None);
}

// X-Ray tries no other item once the nearest is hidden.
#[test]
fn a_solid_face_hides_an_item_behind_it() {
  let mut walled: GameState = game_in(wall(1.0));

  item(&mut walled, Vec3::new(0.0, 0.0, 1.5));
  item(&mut walled, Vec3::new(0.5, 0.0, 0.5));

  assert_eq!(looked_at(&walled), None);

  let mut open: GameState = game();
  let behind: ObjectId = item(&mut open, Vec3::new(0.0, 0.0, 1.5));

  assert_eq!(looked_at(&open), Some(GameLookTarget::Item(behind)));
}

#[test]
fn searches_a_dead_body_the_crosshair_meets_by_its_bones() {
  let mut game: GameState = game();
  let dead: ObjectId = stalker(&mut game, 0.0, Vec3::new(0.0, -1.0, 0.5));

  assert_eq!(looked_at(&game), Some(GameLookTarget::Holder(dead)));

  let mut living: GameState = game_in(PhysicsWorld::new().expect("a world"));

  stalker(&mut living, 1.0, Vec3::new(0.0, -1.0, 0.5));

  assert_eq!(looked_at(&living), None, "a living stalker is not searched");
}

// The crosshair's holder comes before the item nearest the ray, as the actor's use opens a box before its pickup.
#[test]
fn searches_a_box_by_its_ball_before_an_item() {
  let mut game: GameState = game();
  let searched: ObjectId = inventory_box(&mut game, Vec3::new(0.0, 0.0, 1.5));

  item(&mut game, Vec3::new(0.0, 0.0, 1.0));

  assert_eq!(looked_at(&game), Some(GameLookTarget::Holder(searched)));

  let mut walled: GameState = game_in(wall(0.4));

  inventory_box(&mut walled, Vec3::new(0.0, 0.0, 1.5));

  assert_eq!(looked_at(&walled), None, "a wall before its ball hides it");
}

#[test]
fn use_takes_the_item_looked_at_at_its_tick_as_a_take_of_it() {
  let (mut stepper, near): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let mut used: GameState = game();
    let near: ObjectId = item(&mut used, Vec3::new(0.1, 0.0, 1.8));

    (used, near)
  });

  stepper.step([player_control(GameControl::Use)]);

  assert_eq!(stepper.get_state().world.objects.get_parent(near), Some(player_id()));
  assert!(
    stepper.get_state().world.stores.requests.is_empty(),
    "the step takes the use"
  );
  assert_eq!(
    GameStateDigest::of(stepper.get_time().tick, stepper.get_state()),
    digest_stepped(
      || {
        let mut taken: GameState = game();

        item(&mut taken, Vec3::new(0.1, 0.0, 1.8));

        taken
      },
      Some(player_control(GameControl::Inventory(InventoryCommand::Take {
        item: near.get_raw(),
      }))),
    ),
    "the use took it in the tick a take sent with it would"
  );
}

#[test]
fn two_presses_in_one_tick_take_the_two_items_looked_at_in_turn() {
  let (mut stepper, (near, next)): (SyncTestStepper, (ObjectId, ObjectId)) = SyncTestStepper::new_with(|| {
    let mut game: GameState = game();
    let near: ObjectId = item(&mut game, Vec3::new(0.1, 0.0, 1.8));
    let next: ObjectId = item(&mut game, Vec3::new(0.3, 0.0, 1.8));

    (game, (near, next))
  });

  stepper.step([player_control(GameControl::Use), player_control(GameControl::Use)]);

  for taken in [near, next] {
    assert_eq!(stepper.get_state().world.objects.get_parent(taken), Some(player_id()));
  }
}

#[test]
fn use_at_nothing_digests_as_no_command() {
  let far = || {
    let mut far: GameState = game();

    item(&mut far, Vec3::new(0.0, 0.0, 2.5));

    far
  };

  assert_eq!(looked_at(&far()), None);
  assert_eq!(
    digest_stepped(far, Some(player_control(GameControl::Use))),
    digest_stepped(far, None)
  );
}

#[test]
fn use_on_a_body_tells_it_searched() {
  let (mut stepper, dead): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let mut game: GameState = game();
    let dead: ObjectId = stalker(&mut game, 0.0, Vec3::new(0.0, -1.0, 0.5));

    (game, dead)
  });
  let events: Vec<GameEvent> = stepper.step([player_control(GameControl::Use)]);
  let searches: Vec<HolderSearch> = events
    .into_iter()
    .filter_map(|event| match event {
      GameEvent::Search(search) => Some(search),
      _ => None,
    })
    .collect();

  assert_eq!(
    searches,
    [HolderSearch {
      owner: player_id(),
      holder: dead,
    }]
  );
  assert!(
    stepper
      .step(Vec::new())
      .iter()
      .all(|event| !matches!(event, GameEvent::Search(_))),
    "told once, for the tick it was used at"
  );
}
