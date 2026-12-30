use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::snapshot::loop_events::LoopEvents;
use crate::snapshot::loop_frame::LoopFrame;
use crate::snapshot::loop_pace::LoopPace;
use crate::snapshot::loop_read::LoopRead;
use crate::snapshot::loop_snapshots::LoopSnapshots;
use crate::snapshot::loop_status::LoopStatus;
use crate::tests::test_state::TestFrame;
use crate::thread::loop_pause_reason::LoopPauseReason;

fn frame(tick: u64, value: f32) -> LoopFrame<TestFrame> {
  LoopFrame {
    tick,
    restores: 0,
    state: TestFrame(value),
  }
}

#[test]
fn reads_nothing_before_the_first_frame_and_that_frame_alone_after_it() {
  let snapshots: LoopSnapshots<TestFrame> = LoopSnapshots::default();
  let now: Instant = Instant::now();

  assert!(snapshots.read(now).is_none());

  snapshots.publish(now, frame(0, 1.0));

  let read: LoopRead<TestFrame> = snapshots
    .read(now + Duration::from_secs(1))
    .expect("a frame was published");

  assert_eq!(*read.latest, frame(0, 1.0));
  assert!(Arc::ptr_eq(&read.previous, &read.latest));
}

#[test]
fn reads_a_tick_behind_between_the_last_two_frames_sharing_them() {
  let snapshots: LoopSnapshots<TestFrame> = LoopSnapshots::default();
  let at: Instant = Instant::now();
  let step: Duration = Duration::from_millis(10);

  snapshots.publish(at, frame(1, 0.0));
  snapshots.publish(at + step, frame(2, 1.0));

  let read = |after: Duration| snapshots.read(at + step + after).expect("a frame was published");
  let halfway: LoopRead<TestFrame> = read(Duration::from_millis(5));

  assert_eq!(read(Duration::ZERO).alpha, 0.0);
  assert!((halfway.alpha - 0.5).abs() < 1e-5);
  assert_eq!(*halfway.previous, frame(1, 0.0));
  assert_eq!(*halfway.latest, frame(2, 1.0));
  assert_eq!(halfway.latest_at, at + step);
  // A late tick holds the latest frame rather than extrapolating.
  assert_eq!(read(Duration::from_millis(30)).alpha, 1.0);
  assert!(Arc::ptr_eq(
    &snapshots.get_latest().expect("the latest"),
    &halfway.latest
  ));
}

#[test]
fn reads_the_loops_time_at_its_latest_tick_while_held_stepping_or_not() {
  let snapshots: LoopSnapshots<TestFrame> = LoopSnapshots::new(Duration::from_millis(10));
  let now: Instant = Instant::now();
  let holds: Vec<LoopPauseReason> = vec![LoopPauseReason::new("developer")];
  let read = || snapshots.read(now).expect("a frame was published");

  snapshots.set_pace(LoopPace::Paused {
    tick: 0,
    holds: holds.clone(),
  });
  snapshots.publish(now, frame(250, 0.0));

  assert_eq!(read().held_at, Some(Duration::from_millis(2_500)));
  assert!(read().is_paused);

  snapshots.set_pace(LoopPace::Stepping { until: 252, holds });
  snapshots.publish(now, frame(251, 0.0));

  // A step keeps the hold, but the loop is not paused.
  assert_eq!(read().held_at, Some(Duration::from_millis(2_510)));
  assert!(!read().is_paused);

  snapshots.set_pace(LoopPace::Running);

  assert_eq!(read().held_at, None, "nothing while it runs");
}

#[test]
fn draws_the_loops_time_between_its_frames_running_and_holds_it_and_its_frames_paused() {
  let snapshots: LoopSnapshots<TestFrame> = LoopSnapshots::new(Duration::from_millis(10));
  let at: Instant = Instant::now();
  let step: Duration = Duration::from_millis(10);

  snapshots.publish(at, frame(100, 0.0));
  snapshots.publish(at + step, frame(101, 0.0));

  let halfway: Instant = at + step + Duration::from_millis(5);
  let running: LoopRead<TestFrame> = snapshots.read(halfway).expect("frames");

  assert!(
    running.drawn_time.abs_diff(Duration::from_micros(1_005_000)) < Duration::from_micros(1),
    "{:?}",
    running.drawn_time
  );
  assert!(!running.is_paused);

  snapshots.set_pace(LoopPace::Paused {
    tick: 101,
    holds: vec![LoopPauseReason::new("developer")],
  });

  // A pause draws the latest tick for as long as it lasts, and the drawn time stands with it.
  let paused: LoopRead<TestFrame> = snapshots.read(halfway).expect("frames");

  assert_eq!(paused.alpha, 1.0);
  assert_eq!(paused.drawn_time, Duration::from_millis(1_010));
  assert_eq!(
    snapshots
      .read(halfway + Duration::from_secs(5))
      .expect("frames")
      .drawn_time,
    Duration::from_millis(1_010)
  );
}

#[test]
fn keeps_every_event_in_order_until_taken() {
  let events: LoopEvents<&str> = LoopEvents::default();

  events.push(3, 0, ["step", "online"]);
  events.push(4, 0, []);
  events.push(5, 1, ["shot"]);

  let taken: Vec<(u64, u64, &str)> = events
    .take()
    .into_iter()
    .map(|event| (event.tick, event.restores, event.event))
    .collect();

  assert_eq!(taken, vec![(3, 0, "step"), (3, 0, "online"), (5, 1, "shot")]);
  assert!(events.take().is_empty());
}

#[test]
fn keeps_the_first_way_the_loop_ended() {
  let snapshots: LoopSnapshots<TestFrame> = LoopSnapshots::default();
  let fault: LoopStatus = LoopStatus::Faulted {
    tick: 9,
    message: String::from("broken"),
  };

  assert_eq!(snapshots.get_status(), LoopStatus::Running);

  snapshots.end(fault.clone());
  snapshots.end(LoopStatus::Stopped);

  assert_eq!(snapshots.get_status(), fault);
}

#[test]
fn checks_a_running_loop_and_refuses_a_faulted_or_stopped_one_saying_how() {
  let refusal = |status: LoopStatus| status.check().err().map(|error| error.to_string()).unwrap_or_default();

  assert!(LoopStatus::Running.check().is_ok());
  assert!(
    refusal(LoopStatus::Faulted {
      tick: 9,
      message: String::from("broken"),
    })
    .contains("the game loop faulted at tick 9: broken")
  );
  assert!(refusal(LoopStatus::Stopped).contains("the game loop stopped"));
}
