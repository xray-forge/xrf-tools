use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use xrf_job::{ThreadHeartbeat, ThreadPriority};

use crate::clock::loop_clock::LoopClock;
use crate::loop_stepper::LoopStepper;
use crate::record::loop_observer::LoopObserver;
use crate::record::loop_replay::LoopReplay;
use crate::record::loop_round_trip::LoopRoundTrip;
use crate::state::loop_state::LoopState;
use crate::thread::loop_control::{LoopControl, LoopModelRefresh};
use crate::thread::loop_ending::LoopEnding;
use crate::thread::loop_holds::LoopHolds;
use crate::thread::loop_outlets::LoopOutlets;
use crate::thread::loop_sent_command::LoopSentCommand;
use crate::thread::loop_step::LoopStep;
use crate::thread::loop_tick_commands::LoopTickCommands;
use crate::timing::loop_tick_times::LoopTickTimes;
use crate::timing::loop_timing_window::LoopTimingWindow;

mod loop_thread_controls;
mod loop_thread_pace;
mod loop_thread_restores;
mod loop_thread_tick;

/// Loop thread state kept between ticks.
///
/// Its aspects are one turn of the loop ([`Self::tick`]), the controls it takes between ticks ([`Self::take`]), its
/// pace, and the loads put in place.
pub(crate) struct LoopThread<S: LoopState> {
  pub outlets: LoopOutlets<S>,
  /// Commands sent for the next tick, which wait here while the loop is held.
  pub sent: Receiver<LoopSentCommand<S>>,
  pub stepper: LoopStepper<S>,
  pub clock: LoopClock,
  /// Current holds; the loop ticks only without any, during a step, or for a command sent past them.
  pub holds: LoopHolds,
  /// Step running under the holds, if any.
  pub step: Option<LoopStep>,
  /// Commands the next tick takes even when the loop is held.
  pub past_holds: Vec<LoopSentCommand<S>>,
  /// Sender that `GameLoop::start` waits on, dropped after the first tick of a state that had not begun.
  pub begun: Option<Sender<()>>,
  /// Recorded session being replayed, until its end.
  pub replay: Option<LoopReplay<S>>,
  /// Tick below which steps replay, shared with the handle (`GameLoop::is_replayed`).
  pub replayed: Arc<AtomicU64>,
  /// Whether the replay's ticks step back to back, each due when the last ends.
  pub is_fast_forward: bool,
  pub observer: Option<Box<dyn LoopObserver<S>>>,
  /// Check that takes the state out and puts it back after each step.
  pub round_trip: Option<Box<dyn LoopRoundTrip<S>>>,
  /// Commands of the next tick; the buffers are kept across ticks, so a tick allocates nothing once they have grown.
  pub commands: LoopTickCommands<S>,
  /// Whether the replay waits for a command its log does not hold.
  pub is_awaiting: bool,
  /// Refreshes of the subscribed models, in arrival order.
  pub subscriptions: Vec<LoopModelRefresh<S>>,
  /// Current tick's times, overwritten each tick.
  pub times: LoopTickTimes,
  /// Tick time aggregates, published each tick.
  pub window: LoopTimingWindow,
}

impl<S: LoopState> LoopThread<S> {
  /// Time a held or waiting thread waits for a control before checking whether to stop.
  const PAUSED_WAIT: Duration = Duration::from_millis(10);

  /// Ticks until `is_stopping`, a fault, or the handle is gone, taking `controls` between ticks.
  pub(crate) fn run(mut self, controls: &Receiver<LoopControl<S>>, is_stopping: &AtomicBool) {
    let mut ending: LoopEnding<S> = LoopEnding {
      outlets: self.outlets.clone(),
      tick: self.get_tick(),
    };

    // Every drawn frame waits for the latest tick, so background work must not delay it.
    if !ThreadPriority::AboveNormal.set_for_current_thread() {
      log::debug!("Game loop runs at normal priority");
    }

    let heartbeat: ThreadHeartbeat = ThreadHeartbeat::start("xrf-game-loop");

    // A recording cut off at its start ends before any step.
    self.end_replay();

    while !is_stopping.load(Ordering::Acquire) {
      heartbeat.beat();
      ending.tick = self.get_tick();

      if self.is_held() || self.is_awaiting {
        match controls.recv_timeout(Self::PAUSED_WAIT) {
          Ok(control) => self.take(control),
          Err(RecvTimeoutError::Timeout) => {}
          Err(RecvTimeoutError::Disconnected) => break,
        }

        continue;
      }

      let is_fast: bool = self.is_fast_forward && self.replay.is_some();
      let due: Instant = if is_fast {
        Instant::now()
      } else {
        self.sleep_until_due()
      };

      for control in controls.try_iter() {
        self.take(control);
      }

      if self.is_held() {
        continue;
      }

      if let Err(fault) = self.tick(due, is_fast) {
        self.outlets.snapshots.fault(self.get_tick(), fault);

        break;
      }
    }

    log::info!("Game loop stopped at tick {}", self.get_tick());
  }

  /// Sleeps until the next tick is due and returns when that was.
  fn sleep_until_due(&self) -> Instant {
    let now: Instant = Instant::now();
    let due: Instant = self.clock.get_instant(self.get_tick() + 1);

    // A timed receive waits less precisely on Windows, and controls are only taken at a tick's start anyway.
    if due > now {
      thread::sleep(due - now);
    }

    due
  }

  /// Returns the tick stepped last.
  fn get_tick(&self) -> u64 {
    self.stepper.get_time().tick
  }

  /// Makes the next tick due one step from now, dropping the time the loop stood still or fell behind.
  fn restart_clock(&mut self) {
    self.clock.slip(self.get_tick(), Instant::now());
  }

  /// Refreshes every subscribed model, dropping those whose handles are gone.
  fn refresh_models(&mut self) {
    xrf_profiler::scope!("loop models");

    let stepper: &LoopStepper<S> = &self.stepper;

    self.subscriptions.retain_mut(|refresh| refresh(stepper));
  }
}
