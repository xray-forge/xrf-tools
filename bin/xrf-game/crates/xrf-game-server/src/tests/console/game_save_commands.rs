//! The save commands over a run's saves in a generated directory: a listing, newest first, a deletion and a load's read,
//! which waits for the saves' owner; and their refusal in a run that keeps none.

use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_state::GameSaveProof;

use crate::console::game_server_line::GameServerLine;
use crate::fixtures::fixture_server::{WAIT, wait_line, write_save};
use crate::save::game_load_outcome::GameLoadOutcome;
use crate::save::game_save_loaded::GameSaveLoaded;
use crate::save::game_save_read::GameSaveRead;
use crate::save::game_server_saves::GameServerSaves;
use crate::tests::fixtures::ServerConsole;

/// Returns the saves `played` keeps.
fn saves(played: &ServerConsole) -> &GameServerSaves {
  played.server.saves.as_ref().expect("the run keeps saves")
}

/// Returns the directory of the saves `played` keeps.
fn directory(played: &ServerConsole) -> PathBuf {
  saves(played).get_store().get_directory().to_path_buf()
}

#[test]
fn lists_the_saves_newest_first_and_deletes_one_by_its_name_whatever_the_case() {
  let mut played: ServerConsole = ServerConsole::with_saves("server-list");

  assert_eq!(wait_line(&mut played.ask("saves")).lines, ["No saves"]);

  write_save(&directory(&played), "first light", 1);
  write_save(&directory(&played), "quicksave_1", 2);

  let listed: Vec<String> = wait_line(&mut played.ask("saves")).lines;

  assert_eq!(listed.len(), 2, "{listed:?}");
  assert!(
    listed[0].starts_with("quicksave_1: zaton, 09:00, tick 40, "),
    "{listed:?}"
  );
  assert!(
    listed[1].starts_with("first light: zaton, 09:00, tick 40, "),
    "{listed:?}"
  );
  assert_eq!(
    wait_line(&mut played.ask("saves delete FIRST light")).lines,
    ["Deleted 'first light'"]
  );
  assert_eq!(
    wait_line(&mut played.ask("saves delete first light")),
    ConsoleAnswer::fail("No save was deleted: there is no save named 'first light'")
  );
  // Each deletion, done or not, tells a listing shown that it may be stale.
  assert_eq!(saves(&played).get_revision(), 2);
}

#[test]
fn reads_a_loads_save_for_the_saves_owner_and_answers_one_missing_at_once() {
  let mut played: ServerConsole = ServerConsole::with_saves("server-load");

  write_save(&directory(&played), "first light", 1);

  assert_eq!(
    wait_line(&mut played.ask("load second light")),
    ConsoleAnswer::fail("No save was loaded: there is no save named 'second light'")
  );

  let mut reply: ConsoleReply = played.ask("load  first light ");
  let deadline: Instant = Instant::now() + WAIT;
  let read: GameSaveRead = loop {
    if let Some(read) = saves(&played).take_reads().pop() {
      break read;
    }

    assert!(Instant::now() < deadline, "the save was never read");
    thread::sleep(Duration::from_millis(1));
  };

  assert_eq!(read.name, "first light");
  assert_eq!(read.read.file.header.origin.spawn, "all");
  assert!(played.take_effects().is_empty(), "a load asks play for nothing");

  // Answered as the saves' owner does once the save is in place.
  read
    .reply
    .send(Ok(GameLoadOutcome::Loaded(GameSaveLoaded {
      name: read.name.clone(),
      tick: 0,
      differences: Vec::new(),
      notes: Vec::new(),
      proof: GameSaveProof::Proven,
      backup_reason: None,
    })))
    .expect("the line awaits it");

  assert_eq!(
    wait_line(&mut reply).lines,
    vec!["Loaded 'first light' at tick 0, its digest proven"]
  );
}

#[test]
fn refuses_listing_deleting_and_loading_in_a_run_that_keeps_no_saves() {
  let mut played: ServerConsole = ServerConsole::default();

  for (line, refused) in [
    ("saves", "No saves were listed"),
    ("saves delete first light", "No save was deleted"),
    ("load", "No save was loaded"),
  ] {
    assert_eq!(
      played.run(line),
      ConsoleAnswer::fail(format!("{refused}: {}", GameServerLine::NO_SAVES)),
      "{line}"
    );
  }
}
