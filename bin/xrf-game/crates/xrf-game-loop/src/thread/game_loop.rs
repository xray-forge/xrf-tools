use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::task::Waker;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};
use xrf_job::{ThreadHeartbeat, ThreadPriority};

use crate::clock::loop_clock::LoopClock;
use crate::loop_stepper::LoopStepper;
use crate::model::loop_model_read::LoopModelRead;
use crate::model::loop_subscription::LoopSubscription;
use crate::record::loop_logged_restore::LoopLoggedRestore;
use crate::record::loop_observer::LoopObserver;
use crate::record::loop_replay::LoopReplay;
use crate::record::loop_round_trip::LoopRoundTrip;
use crate::record::loop_session::LoopSession;
use crate::snapshot::loop_events::LoopEvents;
use crate::snapshot::loop_frame::LoopFrame;
use crate::snapshot::loop_pace::LoopPace;
use crate::snapshot::loop_snapshots::LoopSnapshots;
use crate::snapshot::loop_status::LoopStatus;
use crate::state::loop_state::LoopState;
use crate::thread::loop_answer::LoopAnswer;
use crate::thread::loop_control::{LoopControl, LoopModelRefresh};
use crate::thread::loop_error::LoopError;
use crate::thread::loop_holds::LoopHolds;
use crate::thread::loop_loaded::LoopLoaded;
use crate::thread::loop_pace_taken::LoopPaceTaken;
use crate::thread::loop_pause_reason::LoopPauseReason;
use crate::thread::loop_reply::LoopReply;
use crate::thread::loop_sent_command::LoopSentCommand;
use crate::thread::loop_step::LoopStep;
use crate::thread::loop_step_taken::LoopStepTaken;
use crate::timing::loop_spans::LoopSpans;
use crate::timing::loop_tick_times::LoopTickTimes;
use crate::timing::loop_timing_window::LoopTimingWindow;

/// Ticks the thread may fall behind before the clock drops the lost time: 0.25 s at the default rate.
const MOST_BEHIND: u64 = 25;

/// Time a held or waiting thread waits for a control before checking whether to stop.
const PAUSED_WAIT: Duration = Duration::from_millis(10);

/// Game loop stepping the game state on a separate thread at its clock's rate.
///
/// Each tick it sleeps until due, takes controls and commands, steps, queues events, publishes the frame and refreshes
/// subscribed models. A step fault stops it and is logged and kept in its status. Dropping it stops and joins the
/// thread.
pub struct GameLoop<S: LoopState> {
  sender: Sender<LoopSentCommand<S>>,
  control: Sender<LoopControl<S>>,
  snapshots: Arc<LoopSnapshots<S::Frame>>,
  events: Arc<LoopEvents<S::Event>>,
  /// End tick of the replay's last part, for messages; `None` for a live session.
  replay_end: Option<u64>,
  /// Tick below which steps replay the recorded session, set by the loop thread.
  ///
  /// It is `u64::MAX` while the replay runs, then the replay's end tick, and 0 after a live load.
  replayed: Arc<AtomicU64>,
  /// Whether the replay's ticks step back to back.
  is_fast_forward: bool,
  is_stopping: Arc<AtomicBool>,
  handle: Option<JoinHandle<()>>,
}

impl<S: LoopState> GameLoop<S> {
  /// Starts stepping `stepper` on `clock` as `session` sets up, publishing its current frame at once.
  ///
  /// A state that has not begun (`LoopState::has_begun`) is stepped once before this returns and publishes no frame
  /// before that, so no caller sees it unfinished.
  ///
  /// # Errors
  ///
  /// Returns an error when the thread cannot start, or when a replay acts at the first tick of a state that has not
  /// begun.
  pub fn start(stepper: LoopStepper<S>, clock: LoopClock, session: LoopSession<S>) -> XrfResult<Self> {
    let LoopSession {
      replay,
      observer,
      round_trip,
      waker,
      paused_by,
      is_fast_forward,
    } = session;
    let replay_end: Option<u64> = replay.as_ref().map(LoopReplay::get_end);
    let replayed: Arc<AtomicU64> = Arc::new(AtomicU64::new(if replay.is_some() { u64::MAX } else { 0 }));
    let (sender, receiver) = mpsc::channel::<LoopSentCommand<S>>();
    let (control, controls) = mpsc::channel::<LoopControl<S>>();
    let snapshots: Arc<LoopSnapshots<S::Frame>> = Arc::new(LoopSnapshots::new(clock.get_step()));
    let events: Arc<LoopEvents<S::Event>> = Arc::new(LoopEvents::default());
    let is_stopping: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let mut holds: LoopHolds = LoopHolds::default();
    let window: LoopTimingWindow = LoopTimingWindow::new(&S::get_spans(), clock.get_step());
    let tick: u64 = stepper.get_time().tick;
    let (begun, beginning): (Option<Sender<()>>, Option<Receiver<()>>) = if stepper.get_state().has_begun() {
      snapshots.publish(clock.get_instant(tick), stepper.get_frame());
      (None, None)
    } else if replay.as_ref().is_some_and(|replay| replay.is_taking_by(tick)) {
      return Err(XrfError::invalid(format!(
        "the replay takes a command or a load at tick {tick}, before its state has begun, where no session takes one"
      )));
    } else {
      let (begun, beginning) = mpsc::channel::<()>();

      (Some(begun), Some(beginning))
    };

    if let Some(reason) = paused_by {
      holds.hold(reason);
      log::info!("Game loop starts held by {reason} at tick {tick}, or once its state begins");
    }

    // Lists every span before any is timed.
    snapshots.set_timings(window.get_timings());

    let handle: JoinHandle<()> = thread::Builder::new().name(String::from("xrf-game-loop")).spawn({
      let outlets: LoopOutlets<S> = LoopOutlets {
        snapshots: Arc::clone(&snapshots),
        events: Arc::clone(&events),
        waker,
      };
      let is_stopping: Arc<AtomicBool> = Arc::clone(&is_stopping);
      let thread: LoopThread<S> = LoopThread {
        sent: receiver,
        stepper,
        clock,
        holds,
        step: None,
        past_holds: Vec::new(),
        begun,
        replay,
        replayed: Arc::clone(&replayed),
        is_fast_forward,
        observer,
        round_trip,
        commands: LoopTickCommands::default(),
        is_awaiting: false,
        subscriptions: Vec::new(),
        times: LoopTickTimes::new(S::SYSTEMS.len()),
        window,
      };

      // Set before the thread starts, so a held session is never read as running.
      outlets.snapshots.set_pace(thread.find_pace());

      move || thread.run(&controls, &outlets, &is_stopping)
    })?;

    // Fails once the state began or the loop stopped; a fault is then in the status.
    if let Some(beginning) = beginning {
      let _ = beginning.recv();
    }

    match replay_end {
      Some(end) => log::info!(
        "Game loop started at {:?} a tick, replaying a recorded session to tick {end}",
        clock.get_step()
      ),
      None => log::info!("Game loop started at {:?} a tick", clock.get_step()),
    }

    Ok(Self {
      sender,
      control,
      snapshots,
      events,
      replay_end,
      replayed,
      is_fast_forward,
      is_stopping,
      handle: Some(handle),
    })
  }

  /// Returns whether a replay is running, so a live command would be refused.
  pub fn is_replaying(&self) -> bool {
    self.replayed.load(Ordering::Acquire) == u64::MAX
  }

  /// Returns whether the step from `tick` was replayed rather than live, however late presentation plays it.
  ///
  /// Always `false` for a session that replays nothing.
  pub fn is_replayed(&self, tick: u64) -> bool {
    tick < self.replayed.load(Ordering::Acquire)
  }

  /// Returns whether the step from `tick` was replayed fast-forwarded, so one drawn frame may cover many such ticks.
  pub fn is_fast_forwarded(&self, tick: u64) -> bool {
    self.is_fast_forward && self.is_replayed(tick)
  }

  /// Sends `command` for the next tick, without returning its outcome. A load put in place first drops it.
  ///
  /// # Errors
  ///
  /// Returns an error when a replay is running or the thread stopped; the command is dropped.
  pub fn send(&self, command: S::Command) -> Result<(), LoopError> {
    self.send_sent(LoopSentCommand { command, reply: None })
  }

  /// Sends `command` as `send_answered` does, for the next tick to take even when the loop is held.
  ///
  /// A held loop ticks once for it and stays held. The tick takes it after every command sent before.
  ///
  /// # Errors
  ///
  /// Returns an error as `send` does; the command is dropped.
  pub fn send_past_holds(&self, command: S::Command) -> Result<Receiver<LoopReply<S::Error>>, LoopError> {
    self.check_live()?;

    let (reply, answer) = mpsc::channel::<LoopReply<S::Error>>();
    let sent: LoopSentCommand<S> = LoopSentCommand {
      command,
      reply: Some(reply),
    };

    self
      .control
      .send(LoopControl::SendPastHolds(sent))
      .map_err(|_| LoopError::Stopped)?;

    Ok(answer)
  }

  /// Sends `command` as `send` does and replies with the tick that took it and its outcome.
  ///
  /// The reply comes after the tick's step and before its frame, or never when the thread stops first. A load put in
  /// place first drops the command and replies `LoopError::Restored`.
  ///
  /// # Errors
  ///
  /// Returns an error as `send` does; the command is dropped.
  pub fn send_answered(&self, command: S::Command) -> Result<Receiver<LoopReply<S::Error>>, LoopError> {
    let (reply, answer) = mpsc::channel::<LoopReply<S::Error>>();

    self.send_sent(LoopSentCommand {
      command,
      reply: Some(reply),
    })?;

    Ok(answer)
  }

  /// Supplies `command` to the replay waiting for it (`LoopSnapshots::get_awaited`).
  ///
  /// The current tick takes it once no hold keeps the loop still, and replies as `send_answered` does. No reply comes
  /// when the thread stops first or the replay waits for none.
  pub fn supply(&self, command: S::Command) -> Receiver<LoopReply<S::Error>> {
    let (reply, answer) = mpsc::channel::<LoopReply<S::Error>>();

    self.send_control(LoopControl::Supply(LoopSentCommand {
      command,
      reply: Some(reply),
    }));

    answer
  }

  /// Stops the loop as faulted with `error`, for a replay whose awaited command cannot be supplied.
  pub fn fault(&self, error: &XrfError) {
    let tick: u64 = self.snapshots.get_latest().map_or(0, |frame| frame.tick);

    log::error!("Game loop faulted at tick {tick} and steps no further: {error}");
    self.snapshots.end(LoopStatus::Faulted {
      tick,
      message: error.to_string(),
    });
    self.is_stopping.store(true, Ordering::Release);
  }

  /// Sends `sent` unless replaying or stopped.
  fn send_sent(&self, sent: LoopSentCommand<S>) -> Result<(), LoopError> {
    self.check_live()?;
    self.sender.send(sent).map_err(|_| LoopError::Stopped)
  }

  /// Refuses a live command while replaying.
  fn check_live(&self) -> Result<(), LoopError> {
    match self.replay_end {
      Some(end) if self.is_replaying() => Err(LoopError::Replaying { end }),
      _ => Ok(()),
    }
  }

  /// Returns the published frames, status and pace.
  pub fn get_snapshots(&self) -> &Arc<LoopSnapshots<S::Frame>> {
    &self.snapshots
  }

  /// Returns the pending step events.
  pub fn get_events(&self) -> &Arc<LoopEvents<S::Event>> {
    &self.events
  }

  /// Holds the loop for `reason` before its next tick until released; commands wait until it ticks again.
  ///
  /// A step started by `reason` ends at once; another's continues. The reply holds the new pace, already published, and
  /// any ended step. No reply comes after the thread stopped.
  pub fn pause(&self, reason: LoopPauseReason) -> Receiver<LoopPaceTaken> {
    let (reply, answer) = mpsc::channel::<LoopPaceTaken>();

    self.send_control(LoopControl::Pause { reason, reply });

    answer
  }

  /// Releases the hold of `reason` and ends its step, replying as `pause` does.
  ///
  /// With no holds left, the loop ticks again one tick from now and drops the held time.
  pub fn resume(&self, reason: LoopPauseReason) -> Receiver<LoopPaceTaken> {
    let (reply, answer) = mpsc::channel::<LoopPaceTaken>();

    self.send_control(LoopControl::Resume { reason, reply });

    answer
  }

  /// Runs `ticks` ticks, at least one, at the loop's rate despite all holds, then holds for `reason`.
  ///
  /// It replaces a running step. A held loop's first tick is due one tick from now. The pace is published before the
  /// reply.
  pub fn step(&self, reason: LoopPauseReason, ticks: u64) -> Receiver<LoopStepTaken> {
    let (reply, answer) = mpsc::channel::<LoopStepTaken>();

    self.send_control(LoopControl::Step { reason, ticks, reply });

    answer
  }

  /// Reads the state with `read` between ticks, held or not, and replies with the result.
  ///
  /// It wakes the session's waker, so the reader need not wait for a frame. No reply comes after the thread stopped.
  pub fn snapshot<R: Send + 'static>(&self, read: impl FnOnce(&LoopStepper<S>) -> R + Send + 'static) -> Receiver<R> {
    let (reply, answer) = mpsc::channel::<R>();

    self.send_control(LoopControl::Snapshot(Box::new(move |stepper: &LoopStepper<S>| {
      let _ = reply.send(read(stepper));
    })));

    answer
  }

  /// Subscribes to the model `read` builds, kept fresh on the loop thread until the returned handle drops.
  ///
  /// The model is built when the subscription arrives, even on a held loop. After each published frame or load it is
  /// built again only when the read's key changed or a load or a round trip replaced the state. Subscriptions change no
  /// state and reach neither the observer nor a recording.
  pub fn subscribe<R: LoopModelRead<S>>(&self, read: R) -> LoopSubscription<R::Model> {
    let subscription: LoopSubscription<R::Model> = LoopSubscription::new();

    self.send_control(LoopControl::Subscribe(subscription.create_refresh(read)));

    subscription
  }

  /// Replaces the state with what `load` makes of it, moves the loop to `tick`, where that state was saved, and replies
  /// with the result of `load`.
  ///
  /// The frame and pace are published and the observer is notified before the reply. Holds stay, but a running step
  /// ends, since its end was counted on the replaced state. Commands no tick has taken are dropped, since they were
  /// sent to the replaced state. A failed load changes none of this. The load fails until a running replay ends. No
  /// reply comes after the thread stopped.
  pub fn restore<R: Send + 'static>(
    &self,
    tick: u64,
    load: impl FnOnce(&mut S) -> XrfResult<R> + Send + 'static,
  ) -> Receiver<XrfResult<R>> {
    let (reply, answer) = mpsc::channel::<XrfResult<R>>();

    self.send_control(LoopControl::Restore {
      tick,
      load: Box::new(move |stepper: Result<&mut LoopStepper<S>, XrfError>| {
        let restored: XrfResult<R> = stepper.and_then(|stepper| stepper.restore(tick, load));

        LoopLoaded {
          is_restored: restored.is_ok(),
          answer: Box::new(move || {
            let _ = reply.send(restored);
          }),
        }
      }),
    });

    answer
  }

  fn send_control(&self, control: LoopControl<S>) {
    // A stopped thread takes no control, and the caller's receiver then gets no reply.
    let _ = self.control.send(control);
  }
}

impl<S: LoopState> Drop for GameLoop<S> {
  fn drop(&mut self) {
    self.is_stopping.store(true, Ordering::Release);

    if let Some(handle) = self.handle.take()
      && handle.join().is_err()
    {
      log::error!("The game loop's thread panicked");
    }
  }
}

/// Loop thread outputs: frames and status, events, and the waker.
struct LoopOutlets<S: LoopState> {
  snapshots: Arc<LoopSnapshots<S::Frame>>,
  events: Arc<LoopEvents<S::Event>>,
  waker: Option<Waker>,
}

impl<S: LoopState> LoopOutlets<S> {
  /// Wakes the session's reader, if any.
  fn wake(&self) {
    if let Some(waker) = &self.waker {
      waker.wake_by_ref();
    }
  }
}

/// Guard that records how the thread ended and wakes the reader.
///
/// A panic is recorded as a fault and anything else as a stop, unless a fault was recorded first.
struct LoopEnding<'a, S: LoopState> {
  outlets: &'a LoopOutlets<S>,
  tick: u64,
}

impl<S: LoopState> Drop for LoopEnding<'_, S> {
  fn drop(&mut self) {
    self.outlets.snapshots.end(if thread::panicking() {
      LoopStatus::Faulted {
        tick: self.tick,
        message: String::from("the game loop's thread panicked"),
      }
    } else {
      LoopStatus::Stopped
    });
    self.outlets.wake();
  }
}

/// Loop thread state kept between ticks.
struct LoopThread<S: LoopState> {
  /// Commands sent for the next tick, which wait here while the loop is held.
  sent: Receiver<LoopSentCommand<S>>,
  stepper: LoopStepper<S>,
  clock: LoopClock,
  /// Current holds; the loop ticks only without any, during a step, or for a command sent past them.
  holds: LoopHolds,
  /// Step running under the holds, if any.
  step: Option<LoopStep>,
  /// Commands the next tick takes even when the loop is held.
  past_holds: Vec<LoopSentCommand<S>>,
  /// Sender that `GameLoop::start` waits on, dropped after the first tick of a state that had not begun.
  begun: Option<Sender<()>>,
  /// Recorded session being replayed, until its end.
  replay: Option<LoopReplay<S>>,
  /// Tick below which steps replay, shared with the handle (`GameLoop::is_replayed`).
  replayed: Arc<AtomicU64>,
  /// Whether the replay's ticks step back to back, each due when the last ends.
  is_fast_forward: bool,
  observer: Option<Box<dyn LoopObserver<S>>>,
  /// Check that takes the state out and puts it back after each step.
  round_trip: Option<Box<dyn LoopRoundTrip<S>>>,
  /// Commands of the next tick; the buffers are kept across ticks, so a tick allocates nothing once they have grown.
  commands: LoopTickCommands<S>,
  /// Whether the replay waits for a command its log does not hold.
  is_awaiting: bool,
  /// Refreshes of the subscribed models, in arrival order.
  subscriptions: Vec<LoopModelRefresh<S>>,
  /// Current tick's times, overwritten each tick.
  times: LoopTickTimes,
  /// Tick time aggregates, published each tick.
  window: LoopTimingWindow,
}

impl<S: LoopState> LoopThread<S> {
  fn run(mut self, controls: &Receiver<LoopControl<S>>, outlets: &LoopOutlets<S>, is_stopping: &AtomicBool) {
    let mut ending: LoopEnding<'_, S> = LoopEnding {
      outlets,
      tick: self.stepper.get_time().tick,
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

      if self.is_held() || self.is_awaiting {
        match controls.recv_timeout(PAUSED_WAIT) {
          Ok(control) => self.take(control, outlets),
          Err(RecvTimeoutError::Timeout) => {}
          Err(RecvTimeoutError::Disconnected) => break,
        }

        continue;
      }

      let is_fast: bool = self.is_fast_forward && self.replay.is_some();
      let now: Instant = Instant::now();
      let due: Instant = if is_fast {
        now
      } else {
        self.clock.get_instant(self.stepper.get_time().tick + 1)
      };

      // A timed receive waits less precisely on Windows, and controls are only taken at a tick's start anyway.
      if due > now {
        thread::sleep(due - now);
      }

      for control in controls.try_iter() {
        self.take(control, outlets);
      }

      if self.is_held() {
        continue;
      }

      // A replayed load is put in place before the tick's commands, as when recorded.
      if let Err(error) = self.take_replayed_restores(outlets) {
        let tick: u64 = self.stepper.get_time().tick;

        log::error!("Game loop's replayed load at tick {tick} failed and it steps no further: {error}");
        outlets.snapshots.end(LoopStatus::Faulted {
          tick,
          message: error.to_string(),
        });

        break;
      }

      self.end_replay();

      // Covers the tick from its commands to its observer, without the sleep.
      xrf_profiler::scope!("loop tick");

      // Written only into the tick's times, which the state never reads.
      let started: Instant = Instant::now();

      self.times.lateness = started.saturating_duration_since(due);

      let from: u64 = self.stepper.get_time().tick;
      let is_past_holds: bool = !self.past_holds.is_empty();

      if let Some(awaited) = self.gather(from) {
        log::info!("Game loop waits at tick {from} for '{awaited}', which its replay takes there");
        self.is_awaiting = true;
        outlets.snapshots.set_awaited(Some(awaited));
        outlets.wake();

        continue;
      }

      if let Some(observer) = &mut self.observer {
        observer.on_commands(from, &self.commands.commands);
      }

      let LoopTickCommands {
        commands: taken,
        outcomes,
        ..
      } = &mut self.commands;
      let stepping: Instant = Instant::now();
      let spans: LoopSpans<'_> = LoopSpans::timed(&mut self.times.spans);
      let stepped: XrfResult<Vec<S::Event>> = self
        .stepper
        .step_answered(taken.drain(..), spans, |outcome| outcomes.push(outcome));

      self.times.step = stepping.elapsed();
      self.commands.answer(from);

      match stepped {
        Ok(events) => outlets.events.push(from, self.stepper.get_restores(), events),
        Err(error) => {
          log::error!("Game loop faulted at tick {from} and steps no further: {error}");
          outlets.snapshots.end(LoopStatus::Faulted {
            tick: from,
            message: error.to_string(),
          });

          break;
        }
      }

      let tick: u64 = self.stepper.get_time().tick;

      ending.tick = tick;

      // Runs before the frame and the observer, so both see the returned state.
      if let Some(round_trip) = &mut self.round_trip
        && let Err(error) = self.stepper.round_trip(round_trip.as_mut())
      {
        log::error!("Game loop's round trip at tick {tick} failed and it steps no further: {error}");
        outlets.snapshots.end(LoopStatus::Faulted {
          tick,
          message: error.to_string(),
        });

        break;
      }

      // Moving the clock keeps the frame's due time at the moment it is drawn, and the clock runs on from there after
      // the replay.
      if is_fast {
        self.clock.slip(tick, Instant::now());
      }

      // No frame may show an unfinished state; the waiting `start` returns when the thread ends.
      if self.begun.is_some() && !self.stepper.get_state().has_begun() {
        log::error!("Game loop's state has not begun after its first tick and it steps no further");
        outlets.snapshots.end(LoopStatus::Faulted {
          tick,
          message: String::from("the state did not begin at its first step"),
        });

        break;
      }

      let framing: Instant = Instant::now();
      let frame: LoopFrame<S::Frame> = self.stepper.get_frame();

      self.times.frame = framing.elapsed();
      outlets.snapshots.publish(self.clock.get_instant(tick), frame);

      let modelling: Instant = Instant::now();

      self.refresh_models();
      self.times.models = modelling.elapsed();

      // Dropping the sender releases the waiting `start`, so the pace is set first.
      if let Some(begun) = self.begun.take() {
        log::info!("Game loop's state began at tick {tick}");
        outlets.snapshots.set_pace(self.find_pace());
        drop(begun);
      }

      // The step's last frame is published before the pace shows the loop paused.
      if let Some(step) = self.step
        && tick >= step.until
      {
        self.step = None;
        self.holds.hold(step.reason);
        log::info!("Game loop paused at tick {tick} by {}, its step done", step.reason);
        outlets.snapshots.set_pace(self.find_pace());
      } else if is_past_holds && self.is_held() {
        outlets.snapshots.set_pace(self.find_pace());
      }

      {
        xrf_profiler::scope!("loop wake");

        outlets.wake();
      }

      if let Some(observer) = &mut self.observer {
        xrf_profiler::scope!("loop observer");
        observer.on_step(&self.stepper);
      }

      self.end_replay();

      let now: Instant = Instant::now();

      self.times.tick = now.saturating_duration_since(started);
      self.window.record(&self.times);
      outlets.snapshots.set_timings(self.window.get_timings());

      let behind: u64 = self.clock.get_tick_at(now).saturating_sub(tick);

      if behind > MOST_BEHIND {
        log::warn!("Game loop fell {behind} ticks behind its clock, which gives that time up");
        self.clock.slip(tick, now);
      }
    }

    log::info!("Game loop stopped at tick {}", self.stepper.get_time().tick);
  }

  /// Collects the commands `tick` takes, returning the name of one the replay must be supplied.
  ///
  /// A live session takes what arrived. A replay takes the log's commands, without replies, and drops live ones, so
  /// their receivers get no answer. After a supply, the next call continues behind the supplied command.
  fn gather(&mut self, tick: u64) -> Option<String> {
    if let Some(replay) = &mut self.replay {
      self.sent.try_iter().for_each(drop);

      for command in replay.take_at(tick) {
        self.commands.push(LoopSentCommand { command, reply: None });
      }

      return replay.take_awaited(tick);
    }

    for sent in self.sent.try_iter().chain(self.past_holds.drain(..)) {
      self.commands.push(sent);
    }

    None
  }

  /// Ends the replay once its last part is over and notifies the observer. The next tick takes live commands.
  fn end_replay(&mut self) {
    let tick: u64 = self.stepper.get_time().tick;

    if self.replay.take_if(|replay| replay.is_ended(tick)).is_none() {
      return;
    }

    log::info!("Game loop replayed its recorded session to tick {tick} and takes live commands from here");

    if let Some(observer) = &mut self.observer {
      observer.on_replay_end(&self.stepper);
    }

    self.replayed.store(tick, Ordering::Release);
  }

  /// Drops every command no tick has taken, replying `LoopError::Restored` to the senders that listen.
  fn drop_waiting(&mut self) {
    let mut dropped: usize = 0;

    for LoopSentCommand { command: _, reply } in self.sent.try_iter().chain(self.past_holds.drain(..)) {
      dropped += 1;

      // The sender may have stopped listening.
      if let Some(reply) = reply {
        let _ = reply.send(Err(LoopError::Restored));
      }
    }

    if dropped > 0 {
      log::info!("Game loop dropped {dropped} commands sent before its load");
    }
  }

  /// Puts in place each load the recording took at the current tick, as `take` does a live one.
  ///
  /// # Errors
  ///
  /// Returns the load's error, after which the replay cannot follow its recording.
  fn take_replayed_restores(&mut self, outlets: &LoopOutlets<S>) -> XrfResult<()> {
    loop {
      let from: u64 = self.stepper.get_time().tick;
      let Some(LoopLoggedRestore { tick: to, load }) =
        self.replay.as_mut().and_then(|replay| replay.take_restore(from))
      else {
        return Ok(());
      };

      self.stepper.restore(to, load)?;
      self.finish_restore(from, to, outlets);
    }
  }

  /// Continues from a load that moved the loop from tick `from` to `to`.
  ///
  /// It ends a running step, restarts the clock at `to`, publishes the pace and frame, refreshes the subscribed models
  /// and notifies the observer.
  fn finish_restore(&mut self, from: u64, to: u64, outlets: &LoopOutlets<S>) {
    match self.step.take() {
      Some(step) => log::info!(
        "Game loop restored at tick {to}, from tick {from}, its step to tick {} stopped",
        step.until
      ),
      None => log::info!("Game loop restored at tick {to}, from tick {from}"),
    }

    // The next tick is due one step from now.
    self.clock.slip(to, Instant::now());
    outlets.snapshots.set_pace(self.find_pace());
    outlets
      .snapshots
      .publish(self.clock.get_instant(to), self.stepper.get_frame());
    self.refresh_models();

    if let Some(observer) = &mut self.observer {
      observer.on_restore(from, &self.stepper);
    }
  }

  /// Refreshes every subscribed model, dropping those whose handles are gone.
  fn refresh_models(&mut self) {
    xrf_profiler::scope!("loop models");

    let stepper: &LoopStepper<S> = &self.stepper;

    self.subscriptions.retain_mut(|refresh| refresh(stepper));
  }

  /// Ends the step `reason` started, if any, returning its target tick.
  fn end_step(&mut self, reason: LoopPauseReason) -> Option<u64> {
    let step: LoopStep = self.step.filter(|step| step.reason == reason)?;

    self.step = None;

    Some(step.until)
  }

  /// Returns whether the loop is still: held, without a step or a command sent past the holds, and its state has begun.
  fn is_held(&self) -> bool {
    !self.holds.is_empty() && self.step.is_none() && self.past_holds.is_empty() && self.begun.is_none()
  }

  /// Returns the current pace as the snapshots publish it.
  fn find_pace(&self) -> LoopPace {
    match self.step {
      Some(step) => LoopPace::Stepping {
        until: step.until,
        holds: self.holds.list(),
      },
      None if self.holds.is_empty() => LoopPace::Running,
      None if !self.past_holds.is_empty() => LoopPace::Stepping {
        until: self.stepper.get_time().tick + 1,
        holds: self.holds.list(),
      },
      None => LoopPace::Paused {
        tick: self.stepper.get_time().tick,
        holds: self.holds.list(),
      },
    }
  }

  /// Takes one control and wakes the reader.
  ///
  /// The pace is published before the reply. The wake is explicit because a held loop publishes no frame that would
  /// wake it.
  fn take(&mut self, control: LoopControl<S>, outlets: &LoopOutlets<S>) {
    xrf_profiler::scope!("loop control");

    let tick: u64 = self.stepper.get_time().tick;

    match control {
      LoopControl::Pause { reason, reply } => {
        let was_held: bool = self.is_held();
        let is_new: bool = self.holds.hold(reason);
        let ended_step: Option<u64> = self.end_step(reason);

        match ended_step {
          Some(until) => log::info!("Game loop paused at tick {tick} by {reason}, its step to tick {until} stopped"),
          None if is_new && !was_held && self.step.is_none() => {
            log::info!("Game loop paused at tick {tick} by {reason}");
          }
          None if is_new => log::info!("Game loop held at tick {tick} by {reason} too"),
          None => {}
        }

        let pace: LoopPace = self.find_pace();

        outlets.snapshots.set_pace(pace.clone());
        // The sender may have stopped listening.
        let _ = reply.send(LoopPaceTaken { pace, ended_step });
      }
      LoopControl::Resume { reason, reply } => {
        let was_held: bool = self.is_held();

        if self.holds.release(reason) {
          log::info!("Game loop let go by {reason} at tick {tick}");
        }

        // Releasing the hold a step was started with also ends the step.
        let ended_step: Option<u64> = self.end_step(reason);

        if was_held && !self.is_held() {
          log::info!("Game loop resumed at tick {tick}");
          // The next tick is due one step from now, dropping the held time.
          self.clock.slip(tick, Instant::now());
        }

        let pace: LoopPace = self.find_pace();

        outlets.snapshots.set_pace(pace.clone());
        let _ = reply.send(LoopPaceTaken { pace, ended_step });
      }
      LoopControl::Step { reason, ticks, reply } => {
        let was_held: bool = self.is_held();
        let until: u64 = tick.saturating_add(ticks.max(1));

        self.holds.hold(reason);
        self.step = Some(LoopStep { until, reason });

        if was_held {
          // The first tick is due one step from now, dropping the held time.
          self.clock.slip(tick, Instant::now());
        }

        log::info!("Game loop steps from tick {tick} to {until}, asked by {reason}");
        outlets.snapshots.set_pace(self.find_pace());
        let _ = reply.send(LoopStepTaken { from: tick, until });
      }
      LoopControl::Snapshot(read) => read(&self.stepper),
      LoopControl::Subscribe(mut refresh) => {
        if refresh(&self.stepper) {
          self.subscriptions.push(refresh);
        }
      }
      LoopControl::Restore { tick: to, load } => {
        let loaded: LoopLoaded = match &self.replay {
          Some(replay) => load(Err(XrfError::invalid(format!(
            "A replay takes no load of its own before it ends at tick {}, only those its recording took",
            replay.get_end()
          )))),
          None => load(Ok(&mut self.stepper)),
        };

        if loaded.is_restored {
          // The live session left the replay's ticks, so no step from here was replayed.
          self.replayed.store(0, Ordering::Release);
          // Dropped before the frame is published, so a command answering that frame is kept.
          self.drop_waiting();
          self.finish_restore(tick, to, outlets);
        }

        (loaded.answer)();
      }
      LoopControl::SendPastHolds(sent) => {
        if self.is_held() {
          // The tick is due one step from now, dropping the held time.
          self.clock.slip(tick, Instant::now());
        }

        self.past_holds.push(sent);
        outlets.snapshots.set_pace(self.find_pace());
      }
      // A command no replay waits for is dropped, and its sender gets no reply.
      LoopControl::Supply(sent) => {
        if self.is_awaiting {
          self.commands.push(sent);
          self.is_awaiting = false;
          outlets.snapshots.set_awaited(None);
          // The tick is due one step from now, dropping the time waited.
          self.clock.slip(tick, Instant::now());
        }
      }
    }

    outlets.wake();
  }
}

/// Commands of one tick with their reply channels and outcomes; emptied by each tick.
struct LoopTickCommands<S: LoopState> {
  commands: Vec<S::Command>,
  replies: Vec<Option<Sender<LoopReply<S::Error>>>>,
  outcomes: Vec<Result<(), S::Error>>,
}

impl<S: LoopState> Default for LoopTickCommands<S> {
  fn default() -> Self {
    Self {
      commands: Vec::new(),
      replies: Vec::new(),
      outcomes: Vec::new(),
    }
  }
}

impl<S: LoopState> LoopTickCommands<S> {
  /// Adds a command with its reply channel.
  fn push(&mut self, LoopSentCommand { command, reply }: LoopSentCommand<S>) {
    self.commands.push(command);
    self.replies.push(reply);
  }

  /// Replies to each sender that listens with its command's outcome at `tick`, logs refusals, and clears both lists.
  fn answer(&mut self, tick: u64) {
    for (reply, outcome) in self.replies.drain(..).zip(self.outcomes.drain(..)) {
      if let Err(refusal) = &outcome {
        log::info!("Game loop refused a command at tick {tick}: {refusal}");
      }

      // The sender may have stopped listening.
      if let Some(reply) = reply {
        let _ = reply.send(Ok(LoopAnswer { tick, outcome }));
      }
    }
  }
}
