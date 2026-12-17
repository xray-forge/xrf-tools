//! A replay run by the server to its recording's end: its verdict told once, before a fault met past the end, a fault
//! before it returned, and no verdict told of a replay that plays on.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::{LoopObserver, LoopRoundTrip, LoopStatus, LoopStepper};
use xrf_game_state::{GameCommand, GameState};

use crate::fixtures::fixture_game_server::create_played_server_with;
use crate::fixtures::fixture_server::WAIT;
use crate::flow::game_server::GameServer;
use crate::flow::game_server_notice::GameServerNotice;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::game_session::GameSession;
use crate::session::record::game_replay_verdict::{GameReplayVerdict, GameReplayVerdictSlot};

/// Tick the test replay's recording ends at.
const END: u64 = 4;

/// Check of a replay whose recording ends at [`END`], setting its verdict there as a recording's check does.
struct EndingCheck(GameReplayVerdictSlot);

impl LoopObserver<GameState> for EndingCheck {
  fn on_commands(&mut self, _tick: u64, _commands: &[GameCommand]) {}

  fn on_step(&mut self, stepper: &LoopStepper<GameState>) {
    if stepper.get_time().tick == END {
      self.0.set(parted()).expect("the end is stepped once");
    }
  }

  fn on_restore(&mut self, _from: u64, _stepper: &LoopStepper<GameState>) {}
}

/// Round trip that fails at its tick, at which the loop faults.
struct FaultAt(u64);

impl LoopRoundTrip<GameState> for FaultAt {
  fn round_trip(&mut self, tick: u64, _state: &mut GameState) -> XrfResult<()> {
    if tick == self.0 {
      return Err(XrfError::invalid("told to fail"));
    }

    Ok(())
  }
}

/// Returns the verdict of the test replay: parted from its recording by tick 2.
fn parted() -> GameReplayVerdict {
  GameReplayVerdict {
    end: END,
    matched: 1,
    recorded: 2,
    parted_at: Some(2),
    parted_fields: None,
    is_recorded_again: false,
  }
}

/// Creates a server on the tree `name` running the test replay, which ends the run at its end when `is_exit_at_end`,
/// its loop faulting at tick `fault` when given.
fn replaying(name: &str, is_exit_at_end: bool, fault: Option<u64>) -> GameServer<()> {
  create_played_server_with(name, &[], |session: &mut GameSession| {
    let verdict: GameReplayVerdictSlot = GameReplayVerdictSlot::default();

    session.recording = Some(GameRecordingRequest::Replay {
      file: PathBuf::from("walk.jsonl"),
      record: None,
      is_fast_forward: true,
      is_exit_at_end,
      save_every: None,
    });
    session.loop_session.observer = Some(Box::new(EndingCheck(Arc::clone(&verdict))));
    session.loop_session.round_trip = fault.map(|tick| Box::new(FaultAt(tick)) as Box<dyn LoopRoundTrip<GameState>>);
    session.replay_verdict = Some(verdict);
  })
}

/// Takes the verdicts `server` told since the last take.
fn take_verdicts(server: &mut GameServer<()>) -> Vec<GameReplayVerdict> {
  server
    .take_notices()
    .into_iter()
    .filter_map(|notice| match notice {
      GameServerNotice::Replayed(verdict) => Some(verdict),
      _ => None,
    })
    .collect()
}

/// Waits until `server`'s loop, unpumped, stopped at its fault or stepped past [`END`].
fn wait_past_end(server: &GameServer<()>) {
  let deadline: Instant = Instant::now() + WAIT;

  while server.get_simulation().is_some_and(|simulation| {
    let is_before: bool = simulation.get_latest().is_none_or(|frame| frame.tick <= END);

    is_before && simulation.get_status() == LoopStatus::Running
  }) {
    assert!(Instant::now() < deadline, "the loop never passed the recording's end");
    std::thread::sleep(Duration::from_millis(1));
  }
}

#[test]
fn tells_the_verdict_of_a_replay_once_at_its_recordings_end() {
  let mut server: GameServer<()> = replaying("replay-ended", true, None);

  server.pump().expect("the loop steps");
  wait_past_end(&server);
  server.pump().expect("the loop steps");

  assert_eq!(take_verdicts(&mut server), [parted()]);

  server.pump().expect("the loop steps");

  assert_eq!(take_verdicts(&mut server), []);
}

#[test]
fn tells_the_verdict_before_a_fault_met_past_the_recordings_end() {
  let mut server: GameServer<()> = replaying("replay-fault-after", true, Some(END + 1));

  wait_past_end(&server);
  server.pump().expect("the verdict is told first");

  assert_eq!(take_verdicts(&mut server), [parted()]);

  let fault: String = server.pump().expect_err("the fault is told next").to_string();

  assert!(fault.contains("told to fail"), "{fault}");
}

#[test]
fn returns_a_fault_met_before_the_recordings_end_with_no_verdict() {
  let mut server: GameServer<()> = replaying("replay-fault-before", true, Some(END - 1));

  wait_past_end(&server);

  let fault: String = server.pump().expect_err("the loop faulted").to_string();

  assert!(fault.contains("told to fail"), "{fault}");
  assert_eq!(take_verdicts(&mut server), []);
}

#[test]
fn tells_no_verdict_of_a_replay_that_plays_on_past_its_recordings_end() {
  let mut server: GameServer<()> = replaying("replay-plays-on", false, None);

  wait_past_end(&server);
  server.pump().expect("the loop steps");

  assert_eq!(take_verdicts(&mut server), []);
}
