//! The player's record on the level played, and the reads that find and show objects there.

use std::time::Duration;

use xrf_game_contract::MovementAction;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRegistry};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::{
  LEVEL, SPAWN_LEVEL, assert_near, holds_player, player_id, press, state, travel_state,
};

use crate::read::find::game_find_read::GameFindRead;
use crate::read::find::game_find_report::GameFindReport;
use crate::read::find::game_goto_read::GameGotoRead;
use crate::read::find::game_goto_report::GameGotoReport;
use crate::read::game_read::GameRead;

#[test]
fn stands_the_players_record_on_the_level_played_from_the_start_not_on_the_spawns() {
  let started: GameState = state();
  let place: ObjectPlace = started.world.objects.get_place(player_id()).expect("a place");

  // Where movement stands its feet, on the level played, teleported with no way between; on no vertex of a graph that
  // holds none, nor a node of a level without an AI map.
  assert_near(place.position, started.get_player_mover().expect("a mover").get_feet());
  assert_eq!(place.level, Some(LEVEL));
  assert_eq!((place.game_vertex, place.level_vertex), (None, None));
  assert_eq!(
    travel_state()
      .world
      .objects
      .get_place(player_id())
      .expect("a place")
      .game_vertex,
    Some(0),
    "the level's vertex nearest the feet"
  );
  assert!(holds_player(&started.world.objects, LEVEL));
  assert!(!holds_player(&started.world.objects, SPAWN_LEVEL));
  assert_eq!(started.world.objects.get_teleports(player_id()).count, 1);

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), started);

  stepper.step([press(MovementAction::Forward, true)]).expect("a step");
  stepper.step([]).expect("a step");

  let objects: &ObjectRegistry = &stepper.get_state().world.objects;

  // Kept on the level played as it flies, moved there, never teleported again.
  assert_eq!(objects.get_level(player_id()), Some(LEVEL));
  assert!(holds_player(objects, LEVEL));
  assert_eq!(objects.get_teleports(player_id()).count, 1);

  // The actor's level is the level played: its own row and the field's stand on it, and `goto` shows an object there.
  let found: GameFindReport = GameFindRead {
    text: String::from("actor"),
    rows: GameFindRead::ROWS,
  }
  .read(&stepper);

  assert_eq!(found.actor_level, Some(LEVEL));
  assert!(found.rows.iter().all(|row| row.is_on_actor_level));
  assert!(found.rows.iter().any(|row| row.id == player_id()));

  let stalker: GameFindReport = GameFindRead {
    text: String::from("stalker_2"),
    rows: GameFindRead::ROWS,
  }
  .read(&stepper);

  assert!(stalker.rows[0].is_on_actor_level && stalker.rows[0].distance_m.is_some());

  let shown: GameGotoReport = GameGotoRead {
    id: ObjectId::of_index(2),
  }
  .read(&stepper);

  assert_eq!(shown.actor_level, Some(LEVEL));
  assert!(shown.find_shown().is_ok(), "{:?}", shown.find_shown());
}
