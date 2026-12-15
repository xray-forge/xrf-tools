use std::sync::Arc;
use std::time::Duration;

use xrf_game_death::BodyReleaseConfig;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRecord, ObjectRegistry};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::fixtures::fixture_states::{LEVEL, player_id, record, state, static_data_mut};
use crate::state::game_state::GameState;

/// The test game keeping one corpse at once, released from 10 m of the player as soon as it lies.
fn game() -> GameState {
  let mut game: GameState = state();

  static_data_mut(&mut game).body_release = BodyReleaseConfig {
    min_distance: 10.0,
    idle_after_death: Duration::ZERO,
    max_bodies: 1,
  };

  game
}

/// Creates a dead stalker `ahead` metres along +Z of the player.
fn dead(game: &mut GameState, ahead: f32) -> ObjectId {
  let objects: &mut ObjectRegistry = &mut game.world.objects;
  let standing: Vec3 = objects
    .get_place(player_id())
    .expect("the player stands somewhere")
    .position;
  let body: ObjectId = objects
    .create(
      record(
        String::from("dead"),
        ClsId::AiStlS,
        standing + Vec3::Z * ahead,
        ObjectRecord::NO_SPAWN_ID,
      ),
      Some(LEVEL),
    )
    .expect("an id");

  objects.set_creature(body, ObjectCreature { health: 0.0 });

  body
}

/// A tick of 10 ms at `tick`.
fn at(tick: u64) -> LoopTime {
  LoopTime {
    tick,
    ..LoopTime::new(Duration::from_millis(10))
  }
}

#[test]
fn a_corpse_over_the_cap_releases_the_farthest_beyond_reach() {
  let mut game: GameState = game();
  let far: ObjectId = dead(&mut game, 300.0);
  let near: ObjectId = dead(&mut game, 50.0);

  game.register_corpse(far, &at(1));
  assert!(
    game.world.objects.get_records().get(far).is_some(),
    "one corpse is within the cap"
  );

  game.register_corpse(near, &at(2));

  assert!(game.world.objects.get_records().get(far).is_none());
  assert_eq!(
    game
      .world
      .stores
      .corpses
      .get_list()
      .iter()
      .map(|corpse| corpse.body)
      .collect::<Vec<ObjectId>>(),
    [near]
  );
}

#[test]
fn a_body_with_a_story_id_or_kept_by_the_hook_is_never_registered() {
  let mut game: GameState = game();
  let story: ObjectId = dead(&mut game, 300.0);
  let kept: ObjectId = dead(&mut game, 300.0);
  let mut record: ObjectRecord = game.world.objects.get_records().get(story).expect("the body").clone();

  record.story_id = Some(7);
  game.world.objects.release(story);

  let story: ObjectId = game.world.objects.create(record, Some(LEVEL)).expect("an id");

  game.world.objects.set_creature(story, ObjectCreature { health: 0.0 });
  game
    .hooks
    .death
    .can_release
    .replace(Arc::new(move |_: &ObjectRegistry, body: ObjectId| body != kept));
  game.register_corpse(story, &at(1));
  game.register_corpse(kept, &at(1));

  assert!(game.world.stores.corpses.is_empty());
}

#[test]
fn a_released_body_leaves_the_corpses() {
  let mut game: GameState = game();
  let body: ObjectId = dead(&mut game, 300.0);

  game.register_corpse(body, &at(1));
  assert!(game.world.stores.corpses.contains(body));
  assert!(game.release(body));
  assert!(game.world.stores.corpses.is_empty());
}
