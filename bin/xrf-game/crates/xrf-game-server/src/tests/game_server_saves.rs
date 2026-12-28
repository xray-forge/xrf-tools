use std::thread;
use std::time::Duration;

use xrf_game_save::{SaveListing, SaveName};

use crate::fixtures::fixture_game_server::create_played_server_with;
use crate::fixtures::fixture_server::saves_directory;
use crate::flow::game_server::GameServer;
use crate::save::game_server_saves::GameServerSaves;
use crate::tests::fixtures::ShownParts;

#[test]
fn a_stop_keeps_the_save_being_written() {
  let mut server: GameServer<ShownParts> = create_played_server_with("stop-writing", &[], |_| {})
    .with_saves(GameServerSaves::new(saves_directory("stop-writing")));
  let name: SaveName = SaveName::new("last light").expect("a save's name");

  // The slow thumbnail keeps the save unwritten as the game stops.
  drop(server.get_saves().expect("the run keeps saves").save(
    server.get_simulation().expect("a game runs").lend_console(),
    Some(name.clone()),
    Some(Box::new(|_| {
      thread::sleep(Duration::from_millis(200));

      Ok(vec![1, 2, 3])
    })),
  ));

  assert!(server.get_saves().expect("the run keeps saves").is_writing());

  server.stop();

  let saves: &GameServerSaves = server.get_saves().expect("the run keeps saves");
  let kept: Option<SaveListing> = saves.get_store().find(&name).expect("the saves list");

  assert!(!saves.is_writing());
  assert!(kept.is_some(), "the save was written before the game stopped");
}
