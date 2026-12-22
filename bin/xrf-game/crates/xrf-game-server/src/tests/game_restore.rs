//! A save loaded while a game plays: put in place of the game settled on its spawn and level, under a load of its own
//! held until its view releases it, or opened from its spawn as a new session; and its asker answered however it ends.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_loop::LoopPace;
use xrf_game_save::{SaveListing, SaveName};
use xrf_game_state::{GamePauseReason, GameRules};
use xrf_job::testing::create_test_pool;
use xrf_logging::{LogFilter, LogLevels};

use crate::console::commands::save::game_save_command::GameSaveCommand;
use crate::console::game_server_commands::GameServerCommands;
use crate::console::game_server_line::GameServerLine;
use crate::fixtures::fixture_game_server::{create_played_server_with, wait_failure};
use crate::fixtures::fixture_server::{WAIT, saves_directory};
use crate::flow::game_flow_stage::GameFlowStage;
use crate::flow::game_server::GameServer;
use crate::flow::game_server_notice::GameServerNotice;
use crate::flow::game_simulation::GameSimulation;
use crate::host::game_host::GameHost;
use crate::level::game_level::GameLevel;
use crate::load::game_load_id::GameLoadId;
use crate::load::game_load_kind::GameLoadKind;
use crate::load::game_load_parts::GameLoadParts;
use crate::save::file::game_save_proof::GameSaveProof;
use crate::save::game_load_answer::GameLoadAnswer;
use crate::save::game_load_outcome::GameLoadOutcome;
use crate::save::game_save_load_report::GameSaveLoadReport;
use crate::save::game_save_read::GameSaveRead;
use crate::save::game_server_saves::GameServerSaves;
use crate::session::game_load_source::GameLoadSource;
use crate::tests::fixtures::ShownParts;
use crate::tests::session::fixtures::level_files;

/// Name of the save every test writes of the game played.
const NAME: &str = "first light";

/// Why a load is answered whose game stopped before the save was in place.
const STOPPED: &str = "the game stopped before the save was loaded";

/// Returns `server`'s running game.
fn simulation<P: GameLoadParts>(server: &GameServer<P>) -> &GameSimulation {
  server.get_simulation().expect("a game runs")
}

/// Returns `server`'s saves.
fn saves<P: GameLoadParts>(server: &GameServer<P>) -> &GameServerSaves {
  server.get_saves().expect("the run keeps saves")
}

/// Returns the name every test's save is under.
fn save_name() -> SaveName {
  SaveName::new(NAME).expect("a save's name")
}

/// Creates a server of parts `P` playing the test game, keeping its saves in directories named `name`, with the game
/// saved as [`NAME`]; returns it with the tick saved at.
fn create_saved_server<P: GameLoadParts<Start = (), Level = ()>>(name: &str) -> (GameServer<P>, u64) {
  create_saved_server_with(name, &[])
}

/// Creates a saved server as [`create_saved_server`] does, its tree holding the level files `levels`, by path.
fn create_saved_server_with<P: GameLoadParts<Start = (), Level = ()>>(
  name: &str,
  levels: &[(&str, Vec<u8>)],
) -> (GameServer<P>, u64) {
  let server: GameServer<P> = create_played_server_with(name, levels, |_| {})
    .with_saves(GameServerSaves::new(saves_directory(&format!("server-{name}"))));
  let tick: u64 = saves(&server)
    .save(simulation(&server).lend_console(), Some(save_name()), None)
    .recv_timeout(WAIT)
    .expect("the save is answered")
    .expect("the game is saved")
    .tick;

  (server, tick)
}

/// Reads `server`'s save as its load's thread does, returning it with what its asker is answered.
fn read<P: GameLoadParts>(server: &GameServer<P>) -> (GameSaveRead, Receiver<GameLoadAnswer>) {
  let (reply, answer): (Sender<GameLoadAnswer>, Receiver<GameLoadAnswer>) = mpsc::channel();
  let listing: SaveListing = saves(server)
    .get_store()
    .find(&save_name())
    .expect("the saves list")
    .expect("the save is kept");

  (
    GameSaveRead {
      name: String::from(NAME),
      read: saves(server).get_store().read(&listing.slot).expect("the save reads"),
      reply,
    },
    answer,
  )
}

/// Loads `server`'s save in place of its game, returning the load and what its asker is answered.
fn restore<P: GameLoadParts>(server: &mut GameServer<P>) -> (GameLoadId, Receiver<GameLoadAnswer>) {
  let (read, answer): (GameSaveRead, Receiver<GameLoadAnswer>) = read(server);

  server.load_read(read);

  (take_restore(&server.take_notices()), answer)
}

/// Returns the load `notices` tell, the save's put in place alone.
fn take_restore<P: GameLoadParts>(notices: &[GameServerNotice<P>]) -> GameLoadId {
  match notices {
    [
      GameServerNotice::Loading {
        load,
        kind: GameLoadKind::Restore,
        name,
        progress,
        ..
      },
    ] => {
      assert_eq!(name, NAME);
      assert!(progress.is_done(), "a save put in place reads no stage");

      *load
    }
    _ => panic!("a save put in place is told as one load"),
  }
}

/// Pumps `server`, woken by its loop, until it tells a notice `is_awaited` takes, returning every notice told.
fn wait_notice<P: GameLoadParts>(
  server: &mut GameServer<P>,
  is_awaited: impl Fn(&GameServerNotice<P>) -> bool,
) -> Vec<GameServerNotice<P>> {
  let deadline: Instant = Instant::now() + WAIT;
  let mut notices: Vec<GameServerNotice<P>> = Vec::new();

  loop {
    server.pump().expect("the game runs on");
    notices.extend(server.take_notices());

    if notices.iter().any(&is_awaited) {
      return notices;
    }

    assert!(Instant::now() < deadline, "the server never told it");
    server.wait(WAIT);
  }
}

/// Pumps `server` until its save is in place, told alone.
fn wait_restored<P: GameLoadParts>(server: &mut GameServer<P>) {
  let notices: Vec<GameServerNotice<P>> = wait_notice(server, |notice| matches!(notice, GameServerNotice::Restored(_)));

  assert_eq!(notices.len(), 1, "a save put in place ends nothing and opens nothing");
}

/// Asserts that `answer` is of the save put in place at `tick`, its digest proven.
fn assert_loaded(answer: &Receiver<GameLoadAnswer>, tick: u64) {
  assert_eq!(
    answer.try_recv().expect("the asker is answered"),
    Ok(GameLoadOutcome::Loaded(GameSaveLoadReport {
      name: String::from(NAME),
      tick,
      differences: Vec::new(),
      notes: Vec::new(),
      proof: GameSaveProof::Proven,
      backup_reason: None,
    }))
  );
}

/// Holds `server`'s loop still as a person's pause does, returning once it stands.
fn pause<P: GameLoadParts>(server: &GameServer<P>) {
  simulation(server)
    .get_loop()
    .pause(GamePauseReason::DEVELOPER)
    .recv_timeout(WAIT)
    .expect("the loop pauses");
}

#[test]
fn puts_a_save_a_load_read_in_place_of_the_game_played_with_no_view() {
  let (mut server, tick): (GameServer<()>, u64) = create_saved_server("restore-headless");
  let (reply, answer): (Sender<GameLoadAnswer>, Receiver<GameLoadAnswer>) = mpsc::channel();

  saves(&server).read(Some(save_name()), reply);

  let notices: Vec<GameServerNotice<()>> =
    wait_notice(&mut server, |notice| matches!(notice, GameServerNotice::Restored(_)));

  // The one load told, then the save in place: the game was neither stopped nor opened again.
  take_restore(&notices[..1]);

  assert_eq!(notices.len(), 2);
  assert_loaded(&answer, tick);
  assert_eq!(
    server.get_stage(),
    GameFlowStage::Playing,
    "with no view the load settles at once"
  );
}

#[test]
fn holds_the_game_until_the_view_of_a_save_in_place_releases_it() {
  let (mut server, tick): (GameServer<ShownParts>, u64) = create_saved_server("restore-hold");
  let (load, answer) = restore(&mut server);

  wait_restored(&mut server);

  assert_loaded(&answer, tick);
  assert_eq!(server.get_stage(), GameFlowStage::Loading, "its view still shows it");
  assert!(
    !simulation(&server).get_pace().is_held_by(GamePauseReason::LOAD),
    "the loop runs under the view"
  );

  server.release(GameLoadId::new(u64::MAX));

  assert_eq!(server.get_stage(), GameFlowStage::Loading, "another load's release");

  server.release(load);

  assert_eq!(server.get_stage(), GameFlowStage::Playing);
}

#[test]
fn holds_the_game_until_a_save_whose_view_gave_way_is_in_place() {
  let (mut server, tick): (GameServer<ShownParts>, u64) = create_saved_server("restore-released");
  let (load, answer) = restore(&mut server);

  server.release(load);

  assert_eq!(server.get_stage(), GameFlowStage::Loading, "the loop has not answered");

  wait_restored(&mut server);

  assert_loaded(&answer, tick);
  assert_eq!(server.get_stage(), GameFlowStage::Playing);
}

#[test]
fn refuses_travel_and_saves_while_a_save_is_put_in_place() {
  let (mut server, _): (GameServer<ShownParts>, u64) = create_saved_server("restore-refusals");

  restore(&mut server);

  assert!(
    server
      .travel("hilltop")
      .expect_err("refused")
      .to_string()
      .contains("a level changes only in a game played, with no load running")
  );

  let log_levels: LogLevels = LogLevels::new(LogFilter::without_directives());
  let reply: ConsoleReply = GameServerCommands::create().execute(
    &mut GameServerLine {
      game: server.get_simulation().map(GameSimulation::lend_console),
      saves: server.get_saves(),
      frame: None,
      is_development: true,
      is_played: server.get_stage() == GameFlowStage::Playing,
      is_loading: server.is_loading(),
      levels: Vec::new(),
      log_levels: &log_levels,
      effects: &mut Vec::new(),
    },
    "save",
  );

  match reply {
    ConsoleReply::Now(answer) => assert_eq!(
      answer,
      ConsoleAnswer::fail(format!("The game was not saved: {}", GameSaveCommand::NOT_PLAYED))
    ),
    ConsoleReply::Later(_) => panic!("a save refused answers at once"),
  }
}

#[test]
fn puts_a_save_in_place_of_a_paused_game_which_stays_paused_at_its_tick() {
  let (mut server, tick): (GameServer<()>, u64) = create_saved_server("restore-paused");

  pause(&server);

  let (_, answer) = restore(&mut server);

  wait_restored(&mut server);

  assert_loaded(&answer, tick);
  assert_eq!(
    simulation(&server).get_pace(),
    LoopPace::Paused {
      tick,
      holds: vec![GamePauseReason::DEVELOPER],
    }
  );
  assert_eq!(simulation(&server).get_latest().expect("its frame").tick, tick);
}

#[test]
fn opens_a_save_of_another_spawn_or_level_from_its_spawn() {
  for (name, spawn, level) in [
    ("restore-other-spawn", "other", "shore"),
    ("restore-other-level", "all", "hilltop"),
  ] {
    let (mut server, _): (GameServer<()>, u64) = create_saved_server(name);
    let (mut read, answer) = read(&server);

    read.read.file.header.origin.spawn = String::from(spawn);
    read.read.file.header.origin.level.name = String::from(level);
    server.load_read(read);

    assert_eq!(
      answer.try_recv().expect("answered at once"),
      Ok(GameLoadOutcome::Opening {
        name: String::from(NAME),
        backup_reason: None,
      })
    );
    assert!(
      matches!(
        server.take_notices().as_slice(),
        [
          GameServerNotice::Stopped,
          GameServerNotice::Loading {
            kind: GameLoadKind::Opening,
            ..
          }
        ]
      ),
      "{name}: the game stops for the new one"
    );
    assert!(server.get_simulation().is_none());

    wait_failure(&mut server);
  }
}

#[test]
fn opens_a_save_read_while_another_is_put_in_place_from_its_spawn() {
  let (mut server, _): (GameServer<ShownParts>, u64) = create_saved_server("restore-twice");
  let (_, first) = restore(&mut server);
  let (second, answer) = read(&server);

  server.load_read(second);

  assert_eq!(
    first.try_recv().expect("the asker is answered"),
    Err(String::from(STOPPED))
  );
  assert!(matches!(answer.try_recv(), Ok(Ok(GameLoadOutcome::Opening { .. }))));
}

#[test]
fn tells_why_a_save_was_not_put_in_place_the_game_playing_on() {
  let (mut server, _): (GameServer<ShownParts>, u64) = create_saved_server("restore-failed");
  let (mut read, answer) = read(&server);

  read.read.file.body = Vec::new();
  server.load_read(read);

  let load: GameLoadId = take_restore(&server.take_notices());
  let notices: Vec<GameServerNotice<ShownParts>> =
    wait_notice(&mut server, |notice| matches!(notice, GameServerNotice::Failed { .. }));
  let reason: String = answer
    .try_recv()
    .expect("the asker is answered")
    .expect_err("a save of no state does not load");

  match notices.as_slice() {
    [
      GameServerNotice::Failed {
        load: told,
        kind: GameLoadKind::Restore,
        failure,
      },
    ] => {
      assert_eq!(*told, load);
      assert_eq!(*failure, reason);
    }
    _ => panic!("a failed save is told as one failed load"),
  }

  assert_eq!(server.get_stage(), GameFlowStage::Playing, "its hold ends unreleased");

  let tick: u64 = simulation(&server).get_latest().map_or(0, |frame| frame.tick);
  let deadline: Instant = Instant::now() + WAIT;

  while simulation(&server).get_latest().is_none_or(|frame| frame.tick <= tick) {
    assert!(Instant::now() < deadline, "the game plays no further");
    server.wait(WAIT);
    server.pump().expect("the game runs on");
  }
}

#[test]
fn answers_the_asker_of_a_save_whose_game_stops_first() {
  let (mut server, _): (GameServer<ShownParts>, u64) = create_saved_server("restore-stopped");
  let (_, answer) = restore(&mut server);

  server.stop();

  assert_eq!(
    answer.try_recv().expect("the asker is answered"),
    Err(String::from(STOPPED))
  );
  assert!(matches!(server.take_notices().as_slice(), [GameServerNotice::Stopped]));
  assert_eq!(server.get_stage(), GameFlowStage::Menu);
}

#[test]
fn leaves_the_load_of_a_game_started_over_a_save_alone() {
  let (mut server, _): (GameServer<ShownParts>, u64) = create_saved_server("restore-replaced");
  let (stale, answer) = restore(&mut server);

  server.start_spawn("all", GameLoadSource::new_game(Some(7), GameRules::default()));

  assert_eq!(
    answer.try_recv().expect("the asker is answered"),
    Err(String::from(STOPPED))
  );

  let load: GameLoadId = match server.take_notices().as_slice() {
    [
      GameServerNotice::Stopped,
      GameServerNotice::Loading {
        load,
        kind: GameLoadKind::Opening,
        ..
      },
    ] => *load,
    _ => panic!("the new game is told after the old one stopped"),
  };

  // The save's view released late lets go of nothing, and the new load's failure is the only one told.
  server.release(stale);

  assert_ne!(stale, load);
  assert_eq!(server.get_stage(), GameFlowStage::Loading);

  let notices: Vec<GameServerNotice<ShownParts>> =
    wait_notice(&mut server, |notice| matches!(notice, GameServerNotice::Failed { .. }));

  assert!(matches!(
    notices.as_slice(),
    [GameServerNotice::Failed {
      load: failed,
      kind: GameLoadKind::Opening,
      ..
    }] if *failed == load
  ));
}

/// The level under the player is about to change, so the save opens its game anew rather than take the crossing's place
/// over a level the loop leaves next.
#[test]
fn opens_a_save_loaded_during_a_seamless_travel_from_its_spawn() {
  let (mut server, _): (GameServer<ShownParts>, u64) =
    create_saved_server_with("restore-over-crossing", &level_files());
  let host: Arc<GameHost> = Arc::clone(simulation(&server).get_levels().get_host());
  let held: GameLevel = GameLevel::open(&host, "hilltop", &create_test_pool(1)).expect("the level opens");

  server.travel("hilltop").expect("a settled game travels");

  assert_eq!(server.get_stage(), GameFlowStage::Playing);

  server.take_notices();

  let (read, answer): (GameSaveRead, Receiver<GameLoadAnswer>) = read(&server);

  server.load_read(read);

  assert!(matches!(
    server.take_notices().as_slice(),
    [
      GameServerNotice::Stopped,
      GameServerNotice::Loading {
        kind: GameLoadKind::Opening,
        ..
      },
    ]
  ));
  assert!(matches!(answer.try_recv(), Ok(Ok(GameLoadOutcome::Opening { .. }))));
  drop(held);
}

/// The save is what the player asked for last, so a travel still waiting for its preload does not follow it.
#[test]
fn gives_up_a_travel_waiting_for_its_preload_for_a_save_put_in_place() {
  let (mut server, tick): (GameServer<()>, u64) = create_saved_server("restore-over-travel");

  server.preload("hilltop").expect("a played game preloads");
  server.travel("hilltop").expect("a settled game travels");

  let (_, answer) = restore(&mut server);

  // The save in place before the server looks, so no pump finds the preload read while its load still runs.
  simulation(&server)
    .get_loop()
    .snapshot(|_| ())
    .recv_timeout(WAIT)
    .expect("the loop answers");
  wait_restored(&mut server);
  assert_loaded(&answer, tick);

  // Time enough for the preload, which reads nothing on this tree, to end.
  let deadline: Instant = Instant::now() + Duration::from_millis(200);

  while Instant::now() < deadline {
    server.wait(Duration::from_millis(10));
    server.pump().expect("the game plays on");
    assert!(server.take_notices().is_empty(), "the travel was given up");
  }

  assert_eq!(server.get_stage(), GameFlowStage::Playing);
}
