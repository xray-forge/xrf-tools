use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use xrf_game_save::{SaveListing, SaveName};

use crate::console::game_server_game::GameServerGame;
use crate::fixtures::fixture_game_server::create_played_server_with;
use crate::fixtures::fixture_server::saves_directory;
use crate::flow::game_server::GameServer;
use crate::save::game_load_answer::GameLoadAnswer;
use crate::save::game_save_answer::GameSaveAnswer;
use crate::save::game_save_read::GameSaveRead;
use crate::save::game_server_saves::GameServerSaves;
use crate::tests::fixtures::ShownParts;

const WAIT: Duration = Duration::from_secs(10);

fn create_server(name: &str) -> GameServer<ShownParts> {
  create_played_server_with(name, &[], |_| {}).with_saves(GameServerSaves::new(saves_directory(name)))
}

fn saves(server: &GameServer<ShownParts>) -> &GameServerSaves {
  server.get_saves().expect("the run keeps saves")
}

fn save_name(name: &str) -> SaveName {
  SaveName::new(name).expect("a save's name")
}

/// Asks for a save whose thumbnail takes `frame`, which keeps it unwritten meanwhile.
fn save(server: &GameServer<ShownParts>, name: &str, frame: Duration) -> Receiver<GameSaveAnswer> {
  let game: GameServerGame<'_> = server.get_simulation().expect("a game runs").lend_console();

  saves(server).save(
    game,
    Some(save_name(name)),
    Some(Box::new(move |_| {
      thread::sleep(frame);

      Ok(vec![1, 2, 3])
    })),
  )
}

fn load_last(server: &GameServer<ShownParts>) -> Receiver<GameLoadAnswer> {
  let (reply, answer): (Sender<GameLoadAnswer>, Receiver<GameLoadAnswer>) = mpsc::channel();

  saves(server).read(None, reply);

  answer
}

/// Takes the saves read once `count` are.
fn wait_reads(server: &GameServer<ShownParts>, count: usize) -> Vec<GameSaveRead> {
  let deadline: Instant = Instant::now() + WAIT;
  let mut reads: Vec<GameSaveRead> = Vec::new();

  while reads.len() < count {
    assert!(Instant::now() < deadline, "the saves were not read");
    thread::sleep(Duration::from_millis(1));
    reads.extend(saves(server).take_reads());
  }

  reads
}

#[test]
fn a_stop_keeps_the_save_being_written() {
  let mut server: GameServer<ShownParts> = create_server("stop-writing");

  drop(save(&server, "last light", Duration::from_millis(200)));

  assert!(saves(&server).is_writing());

  server.stop();

  let kept: Option<SaveListing> = saves(&server)
    .get_store()
    .find(&save_name("last light"))
    .expect("the saves list");

  assert!(!saves(&server).is_writing());
  assert!(kept.is_some(), "the save was written before the game stopped");
}

#[test]
fn a_load_waits_for_the_save_being_written_and_no_save_is_taken_meanwhile() {
  let server: GameServer<ShownParts> = create_server("load-writing");

  save(&server, "before", Duration::ZERO)
    .recv_timeout(WAIT)
    .expect("the save is answered")
    .expect("the game is saved");

  let written: Receiver<GameSaveAnswer> = save(&server, "after", Duration::from_millis(200));
  let _loaded: Receiver<GameLoadAnswer> = load_last(&server);

  assert_eq!(
    save(&server, "between", Duration::ZERO)
      .recv_timeout(WAIT)
      .expect("the save is answered")
      .expect_err("the game is about to be replaced"),
    "a save is being loaded"
  );

  let reads: Vec<GameSaveRead> = wait_reads(&server, 1);

  assert!(written.try_recv().expect("the save is answered").is_ok());

  assert_eq!(
    reads.iter().map(|read| read.name.as_str()).collect::<Vec<_>>(),
    ["after"]
  );
  drop(reads);
  assert!(
    save(&server, "later", Duration::ZERO)
      .recv_timeout(WAIT)
      .expect("answered")
      .is_ok()
  );
}

/// A save that opens as a new game stops the one it replaces, which abandons no load asked for after it.
#[test]
fn a_load_that_opens_a_game_keeps_the_load_asked_after_it() {
  let mut server: GameServer<ShownParts> = create_server("load-twice");

  save(&server, "asked", Duration::ZERO)
    .recv_timeout(WAIT)
    .expect("the save is answered")
    .expect("the game is saved");

  let _first: Receiver<GameLoadAnswer> = load_last(&server);
  let first: GameSaveRead = wait_reads(&server, 1).remove(0);
  let _second: Receiver<GameLoadAnswer> = load_last(&server);

  server.load_read(first);

  // The second save opens over the restore of the first.
  let second: GameSaveRead = wait_reads(&server, 1).remove(0);
  let _third: Receiver<GameLoadAnswer> = load_last(&server);

  server.load_read(second);
  assert!(server.get_simulation().is_none(), "the second load opens a game");
  assert_eq!(wait_reads(&server, 1).len(), 1, "the third load is still read");
}

#[test]
fn a_stop_abandons_the_loads_asked_before_it() {
  let mut server: GameServer<ShownParts> = create_server("stop-loading");

  drop(save(&server, "asked", Duration::from_millis(50)));

  let waiting: Receiver<GameLoadAnswer> = load_last(&server);

  server.stop();

  assert_eq!(
    waiting
      .recv_timeout(WAIT)
      .expect("the load is answered")
      .expect_err("the game stopped"),
    "the game stopped before the save was loaded"
  );
  server.pump().expect("the server plays on");
  assert!(!server.is_loading());
}
