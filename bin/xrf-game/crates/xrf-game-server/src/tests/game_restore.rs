//! Saves loaded while a game runs: restored into it, or opened as a new session.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_loop::{LoopCommandLog, LoopPace};
use xrf_game_save::{SaveListing, SaveName};
use xrf_game_state::fixtures::fixture_states::travel_state;
use xrf_game_state::{GameCommand, GameCommandSource, GamePauseReason, GameState, NewGameOptions};
use xrf_job::testing::create_test_pool;
use xrf_logging::{LogFilter, LogLevels};

use crate::console::commands::save::game_save_command::GameSaveCommand;
use crate::console::game_server_commands::GameServerCommands;
use crate::console::game_server_line::GameServerLine;
use crate::fixtures::fixture_game_server::{create_played_server_with, wait_failure};
use crate::fixtures::fixture_saves::save_context;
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
use crate::save::game_save_loads::GameSaveLoads;
use crate::save::game_save_read::GameSaveRead;
use crate::save::game_server_saves::GameServerSaves;
use crate::session::game_session::GameSession;
use crate::tests::fixtures::{ShownParts, apply_effect, define_effects, wait_load_pause};
use crate::tests::session::fixtures::level_files;

const NAME: &str = "first light";

const STOPPED: &str = "the game stopped before the save was loaded";

fn simulation<P: GameLoadParts>(server: &GameServer<P>) -> &GameSimulation {
  server.get_simulation().expect("a game runs")
}

fn saves<P: GameLoadParts>(server: &GameServer<P>) -> &GameServerSaves {
  server.get_saves().expect("the run keeps saves")
}

fn save_name() -> SaveName {
  SaveName::new(NAME).expect("a save's name")
}

fn create_saved_server<P: GameLoadParts<Start = (), Level = ()>>(name: &str) -> (GameServer<P>, u64) {
  create_saved_server_with(name, &[])
}

fn create_saved_server_with<P: GameLoadParts<Start = (), Level = ()>>(
  name: &str,
  levels: &[(&str, Vec<u8>)],
) -> (GameServer<P>, u64) {
  save_played(name, create_played_server_with(name, levels, |_| {}))
}

fn save_played<P: GameLoadParts>(name: &str, server: GameServer<P>) -> (GameServer<P>, u64) {
  let server: GameServer<P> = server.with_saves(GameServerSaves::new(saves_directory(&format!("server-{name}"))));
  let tick: u64 = saves(&server)
    .save(simulation(&server).lend_console(), Some(save_name()), None)
    .recv_timeout(WAIT)
    .expect("the save is answered")
    .expect("the game is saved")
    .tick;

  (server, tick)
}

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
      loading: Arc::<GameSaveLoads>::default().begin(),
    },
    answer,
  )
}

fn restore<P: GameLoadParts>(server: &mut GameServer<P>) -> (GameLoadId, Receiver<GameLoadAnswer>) {
  let (read, answer): (GameSaveRead, Receiver<GameLoadAnswer>) = read(server);

  server.load_read(read);

  (take_restore(&server.take_notices()), answer)
}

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

fn wait_restored<P: GameLoadParts>(server: &mut GameServer<P>) {
  let notices: Vec<GameServerNotice<P>> = wait_notice(server, |notice| matches!(notice, GameServerNotice::Restored(_)));

  assert_eq!(notices.len(), 1, "a save put in place ends nothing and opens nothing");
}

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

  // Only the load and the restored save are reported: the game neither stopped nor opened again.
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
fn holds_the_game_and_its_loop_until_the_view_of_a_save_in_place_releases_it() {
  let (mut server, tick): (GameServer<ShownParts>, u64) = create_saved_server("restore-hold");
  let (load, answer) = restore(&mut server);

  wait_restored(&mut server);

  assert_loaded(&answer, tick);
  assert_eq!(server.get_stage(), GameFlowStage::Loading, "its view still shows it");
  assert!(simulation(&server).get_pace().is_still_by(GamePauseReason::LOAD));
  assert_eq!(
    simulation(&server).get_latest().expect("its frame").tick,
    tick,
    "no tick passes unseen"
  );

  server.release(GameLoadId::new(u64::MAX));

  assert_eq!(server.get_stage(), GameFlowStage::Loading, "another load's release");

  server.release(load);

  assert_eq!(server.get_stage(), GameFlowStage::Playing);
  wait_load_pause(&server, false);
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
      source: GameCommandSource::Console,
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
  wait_load_pause(&server, false);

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

/// Puts `load` on the player of `server` and pumps until the history of effects tells it.
fn apply_load(server: &mut GameServer<()>) {
  let deadline: Instant = Instant::now() + WAIT;

  simulation(server)
    .send(apply_effect("load"))
    .expect("the loop takes commands");

  while simulation(server).get_histories().effects.get_newest_tick().is_none() {
    assert!(Instant::now() < deadline, "the history never told the effect");
    server.wait(WAIT);
    server.pump().expect("the game runs on");
  }
}

fn list_effect_changes(server: &GameServer<()>) -> Vec<(&'static str, String)> {
  simulation(server)
    .get_histories()
    .effects
    .iter_newest()
    .map(|told| (told.event.kind, told.event.effect.clone()))
    .collect()
}

#[test]
fn starts_the_histories_anew_at_a_load_and_keeps_what_the_loaded_game_tells() {
  let mut server: GameServer<()> = create_played_server_with("restore-histories", &[], |session| {
    let mut game: GameState = travel_state();

    // A game of its own, as the save context shares the configs of the session's.
    game.level.name.clone_from(&session.level);
    define_effects(&mut game);
    session.save_context = Arc::new(save_context(&game.static_data));
    session.state = game;
  })
  .with_saves(GameServerSaves::new(saves_directory("server-restore-histories")));

  saves(&server)
    .save(simulation(&server).lend_console(), Some(save_name()), None)
    .recv_timeout(WAIT)
    .expect("the save is answered")
    .expect("the game is saved");
  apply_load(&mut server);

  assert_eq!(list_effect_changes(&server), [("applied", String::from("load"))]);

  // Paused, so the loaded game tells nothing until the effect below.
  pause(&server);

  let (_, _answer) = restore(&mut server);

  wait_restored(&mut server);
  server.pump().expect("the game runs on");

  assert!(list_effect_changes(&server).is_empty(), "the replaced game's");

  simulation(&server)
    .get_loop()
    .resume(GamePauseReason::DEVELOPER)
    .recv_timeout(WAIT)
    .expect("the loop resumes");
  apply_load(&mut server);
  server.pump().expect("the game runs on");

  assert_eq!(
    list_effect_changes(&server),
    [("applied", String::from("load"))],
    "the loaded game's own stay"
  );
}

#[test]
fn opens_a_save_of_another_level_or_player_as_a_new_session() {
  for (name, level, actor) in [
    ("restore-other-level", "hilltop", "actor"),
    ("restore-other-actor", "shore", "bandit"),
  ] {
    let (mut server, _): (GameServer<()>, u64) = create_saved_server(name);
    let (mut read, answer) = read(&server);

    read.read.file.header.origin.level.name = String::from(level);
    read.read.file.header.player.entity = String::from(actor);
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
fn refuses_a_save_of_a_level_the_world_lacks_the_game_playing_on() {
  let (mut server, _): (GameServer<()>, u64) = create_saved_server("restore-lost-level");
  let (mut read, answer) = read(&server);

  read.read.file.header.origin.level.name = String::from("pripyat");
  server.load_read(read);

  assert_eq!(
    answer.try_recv().expect("answered at once"),
    Err(String::from(
      "it was made on the level 'pripyat', which the world does not have"
    ))
  );
  assert!(server.take_notices().is_empty());
  assert_eq!(server.get_stage(), GameFlowStage::Playing);
}

#[test]
fn refuses_a_save_of_any_level_during_a_replay_which_plays_on() {
  const NAME: &str = "restore-replaying";
  let played: GameServer<()> = create_played_server_with(NAME, &[], |session: &mut GameSession| {
    let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

    log.end_at(u64::MAX);
    session.loop_session.replay = Some(log.into());
  });
  let (mut server, _): (GameServer<()>, u64) = save_played(NAME, played);
  let (own, own_answer) = read(&server);
  let (mut other, other_answer) = read(&server);

  other.read.file.header.origin.level.name = String::from("pripyat");

  for (read, answer) in [(own, own_answer), (other, other_answer)] {
    server.load_read(read);

    assert_eq!(
      answer.try_recv().expect("answered at once"),
      Err(String::from("a replay loads saves only where its recording did"))
    );
  }

  assert!(server.take_notices().is_empty());
  assert!(simulation(&server).get_loop().is_replaying());
}

#[test]
fn puts_a_save_asked_twice_in_place_twice_the_second_under_the_view_of_the_first() {
  let (mut server, tick): (GameServer<ShownParts>, u64) = create_saved_server("restore-twice");
  let (reply, answers): (Sender<GameLoadAnswer>, Receiver<GameLoadAnswer>) = mpsc::channel();

  saves(&server).read(Some(save_name()), reply.clone());
  saves(&server).read(Some(save_name()), reply);

  let mut loads: Vec<GameLoadId> = Vec::new();
  let mut restored: usize = 0;
  let deadline: Instant = Instant::now() + WAIT;

  while restored < 2 {
    assert!(Instant::now() < deadline, "the server never told both");
    server.pump().expect("the game runs on");

    for notice in server.take_notices() {
      match notice {
        GameServerNotice::Loading {
          load,
          kind: GameLoadKind::Restore,
          ..
        } => {
          assert_eq!(
            loads.len(),
            restored,
            "each waits for the loop's answer to the one before"
          );
          loads.push(load);
        }
        GameServerNotice::Restored(_) => restored += 1,
        _ => panic!("the game neither stops nor opens again"),
      }
    }

    server.wait(Duration::from_millis(1));
  }

  assert_loaded(&answers, tick);
  assert_loaded(&answers, tick);

  server.release(loads[0]);

  assert_eq!(
    server.get_stage(),
    GameFlowStage::Loading,
    "the second's view still shows"
  );
  assert!(simulation(&server).get_pace().is_still_by(GamePauseReason::LOAD));

  server.release(loads[1]);
  wait_load_pause(&server, false);

  assert_eq!(server.get_stage(), GameFlowStage::Playing);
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

  server.start_new(NewGameOptions {
    seed: Some(7),
    ..NewGameOptions::default()
  });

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

  // A late release of the first load must not release the new one.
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

/// The travel is about to replace the level, so the save opens as a new session instead of restoring over it.
#[test]
fn opens_a_save_loaded_during_a_seamless_travel_as_a_new_session() {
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
