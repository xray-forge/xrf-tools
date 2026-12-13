use xrf_error::XrfResult;

use crate::record::loop_command_log::LoopCommandLog;
use crate::record::loop_logged_restore::LoopLoggedRestore;
use crate::record::loop_replay::LoopReplay;
use crate::tests::test_state::{TestCommand, TestState};

/// A load putting nothing in place, saved at `tick`.
fn restore(tick: u64) -> LoopLoggedRestore<TestState> {
  LoopLoggedRestore {
    tick,
    load: Box::new(|_: &mut TestState| -> XrfResult<()> { Ok(()) }),
  }
}

/// A log of one command at `tick`.
fn log_at(tick: u64) -> LoopCommandLog<TestCommand> {
  let mut log: LoopCommandLog<TestCommand> = LoopCommandLog::default();

  log.push(tick, TestCommand::Add(1.0)).expect("in order");

  log
}

#[test]
fn takes_each_load_where_the_part_before_it_ends_and_ends_with_the_last_part() {
  let mut replay: LoopReplay<TestState> = LoopReplay::from(log_at(2));

  replay
    .then(6, restore(3), log_at(4))
    .expect("after the commands before it");

  assert_eq!(replay.count_restores(), 1);
  assert_eq!(replay.get_end(), 5);
  assert_eq!(replay.get_part_end(), 6);
  assert!(replay.take_restore(5).is_none());
  // Past the replay's end tick, yet in its first part: it has not ended.
  assert!(!replay.is_ended(5));
  assert_eq!(replay.take_at(2).count(), 1);
  assert_eq!(replay.take_restore(6).map(|restore| restore.tick), Some(3));
  assert_eq!(replay.count_restores(), 0);
  assert!(replay.take_restore(6).is_none());
  assert_eq!(replay.take_at(4).count(), 1);
  assert!(replay.is_ended(5));
}

#[test]
fn refuses_a_load_before_the_commands_it_ends() {
  let mut replay: LoopReplay<TestState> = LoopReplay::from(log_at(7));

  assert!(
    replay
      .then(6, restore(3), LoopCommandLog::default())
      .expect_err("refused")
      .to_string()
      .contains("before the commands it ends")
  );
}
