//! A save job keeps the name it was given in the save's header and writes it in a slot of the store's: the slot of the
//! save named so whatever the case, else one made from the name; with no name, the next quick-save's.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Instant;

use xrf_build_info::build_info;
use xrf_error::{XrfError, XrfResult};
use xrf_game_save::{SaveLevel, SaveName, SavePlayer, SaveRead, SaveSlot, SaveStore};
use xrf_renderer_contract::RenderCapture;

use crate::save::game_save_context::GameSaveContext;
use crate::save::game_save_job::GameSaveJob;
use crate::save::game_save_snapshot::GameSaveSnapshot;
use crate::save::game_save_written::GameSaveWritten;
use crate::state::game_state::GameState;
use crate::tests::fixtures::{squad_state, temporary_directory};

/// Runs a job saving `game` into `store` under `name`, with no frame for its thumbnail.
fn save(game: &GameState, store: &SaveStore, name: Option<&str>) -> GameSaveWritten {
  let (snapshot_sender, snapshot): (Sender<GameSaveSnapshot>, Receiver<GameSaveSnapshot>) = mpsc::channel();
  let (frame_sender, frame): (Sender<XrfResult<RenderCapture>>, Receiver<XrfResult<RenderCapture>>) = mpsc::channel();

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
  frame_sender
    .send(Err(XrfError::invalid("no frame in a test")))
    .expect("the job awaits it");

  GameSaveJob {
    snapshot,
    frame,
    context: Arc::new(GameSaveContext::new(
      String::from("all"),
      &game.static_data,
      &build_info!(),
    )),
    store: store.clone(),
    name: name.map(|name| SaveName::new(name).expect("a name")),
    asked: Instant::now(),
  }
  .run()
  .expect("saved")
}

/// The name the save in `slot` keeps in its header.
fn read_name(store: &SaveStore, slot: &str) -> String {
  let read: SaveRead = store.read(&SaveSlot::new(slot).expect("a slot")).expect("read");

  read.file.header.name
}

#[test]
fn keeps_the_name_in_the_header_and_replaces_the_save_named_so_whatever_the_case() {
  let game: GameState = squad_state();
  let store: SaveStore = SaveStore::new(temporary_directory("save-job-names"));

  let first: GameSaveWritten = save(&game, &store, Some("Before the Bridge"));

  assert_eq!(first.name.as_str(), "Before the Bridge");
  assert!(first.path.ends_with("before_the_bridge.xrfgs"), "{:?}", first.path);
  assert_eq!(read_name(&store, "before_the_bridge"), "Before the Bridge");

  // The same name in another case replaces it in its slot, keeping the name as typed last.
  let again: GameSaveWritten = save(&game, &store, Some("before THE bridge"));

  assert_eq!(again.path, first.path);
  assert_eq!(read_name(&store, "before_the_bridge"), "before THE bridge");
  assert!(
    store
      .get_backup_path(&SaveSlot::new("before_the_bridge").expect("a slot"))
      .exists()
  );

  // Another name the same slot would be made from takes one numbered apart.
  let other: GameSaveWritten = save(&game, &store, Some("Before the bridge?"));

  assert!(other.path.ends_with("before_the_bridge_2.xrfgs"), "{:?}", other.path);
}

#[test]
fn names_a_save_with_no_name_after_the_quick_save_it_takes() {
  let game: GameState = squad_state();
  let store: SaveStore = SaveStore::new(temporary_directory("save-job-quick"));

  let first: GameSaveWritten = save(&game, &store, None);
  let second: GameSaveWritten = save(&game, &store, None);

  assert_eq!(first.name.as_str(), "Quick save 1");
  assert_eq!(second.name.as_str(), "Quick save 2");
  assert!(second.path.ends_with("quicksave_2.xrfgs"), "{:?}", second.path);
  assert_eq!(read_name(&store, "quicksave_1"), "Quick save 1");
}
