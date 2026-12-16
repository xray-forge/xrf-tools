//! A save job keeps the name it was given in the save's header and writes it in a slot of the store's: the slot of the
//! save named so whatever the case, else one made from the name; with no name, the next quick-save's. Its thumbnail is
//! what the frame made, empty with none.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Instant;

use xrf_game_save::{SaveLevel, SaveName, SavePlayer, SaveRead, SaveSlot, SaveStore};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::squad_state;

use crate::fixtures::fixture_saves::save_context;
use crate::fixtures::fixture_server::saves_directory;
use crate::save::file::game_save_snapshot::GameSaveSnapshot;
use crate::save::game_save_frame::GameSaveFrame;
use crate::save::game_save_job::GameSaveJob;
use crate::save::game_save_written::GameSaveWritten;

/// Runs a job saving `game` into `store` under `name`, its thumbnail made by `frame`.
fn save(game: &GameState, store: &SaveStore, name: Option<&str>, frame: Option<GameSaveFrame>) -> GameSaveWritten {
  let (snapshot_sender, snapshot): (Sender<GameSaveSnapshot>, Receiver<GameSaveSnapshot>) = mpsc::channel();

  snapshot_sender
    .send(GameSaveSnapshot {
      tick: 40,
      saved: game.take_saved(),
      game_ms: 0,
      time_of_day_s: 9.0 * 3600.0,
      player: SavePlayer {
        name: String::new(),
        health: 1.0,
      },
      seed: 0,
      level: SaveLevel {
        name: String::from("zaton"),
        identity: game.level.identity,
      },
    })
    .expect("the job awaits it");

  GameSaveJob {
    snapshot,
    frame,
    context: Arc::new(save_context(&game.static_data)),
    store: store.clone(),
    name: name.map(|name| SaveName::new(name).expect("a name")),
    asked: Instant::now(),
  }
  .run()
  .expect("saved")
}

/// Reads the save in `slot`.
fn read(store: &SaveStore, slot: &str) -> SaveRead {
  store.read(&SaveSlot::new(slot).expect("a slot")).expect("read")
}

#[test]
fn keeps_the_name_in_the_header_and_replaces_the_save_named_so_whatever_the_case() {
  let game: GameState = squad_state();
  let store: SaveStore = SaveStore::new(saves_directory("job-names"));

  let first: GameSaveWritten = save(&game, &store, Some("Before the Bridge"), None);

  assert_eq!(first.name.as_str(), "Before the Bridge");
  assert!(first.path.ends_with("before_the_bridge.xrfgs"), "{:?}", first.path);
  assert_eq!(read(&store, "before_the_bridge").file.header.name, "Before the Bridge");

  // The same name in another case replaces it in its slot, keeping the name as typed last.
  let again: GameSaveWritten = save(&game, &store, Some("before THE bridge"), None);

  assert_eq!(again.path, first.path);
  assert_eq!(read(&store, "before_the_bridge").file.header.name, "before THE bridge");
  assert!(
    store
      .get_backup_path(&SaveSlot::new("before_the_bridge").expect("a slot"))
      .exists()
  );

  // Another name the same slot would be made from takes one numbered apart.
  let other: GameSaveWritten = save(&game, &store, Some("Before the bridge?"), None);

  assert!(other.path.ends_with("before_the_bridge_2.xrfgs"), "{:?}", other.path);
}

#[test]
fn names_a_save_with_no_name_after_the_quick_save_it_takes() {
  let game: GameState = squad_state();
  let store: SaveStore = SaveStore::new(saves_directory("job-quick"));

  let first: GameSaveWritten = save(&game, &store, None, None);
  let second: GameSaveWritten = save(&game, &store, None, None);

  assert_eq!(first.name.as_str(), "Quick save 1");
  assert_eq!(second.name.as_str(), "Quick save 2");
  assert!(second.path.ends_with("quicksave_2.xrfgs"), "{:?}", second.path);
  assert_eq!(read(&store, "quicksave_1").file.header.name, "Quick save 1");
}

#[test]
fn keeps_the_thumbnail_the_frame_made_and_none_where_it_made_none() {
  let game: GameState = squad_state();
  let store: SaveStore = SaveStore::new(saves_directory("job-thumbnail"));

  save(&game, &store, Some("framed"), Some(Box::new(|_| Ok(vec![1, 2, 3]))));
  save(
    &game,
    &store,
    Some("unframed"),
    Some(Box::new(|_| Err(String::from("no frame in a test")))),
  );

  assert_eq!(read(&store, "framed").file.thumbnail, [1, 2, 3]);
  assert!(read(&store, "unframed").file.thumbnail.is_empty());
}
