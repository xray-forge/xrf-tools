use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::task::Waker;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};
use xrf_job::ThreadPriority;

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
use crate::state::loop_outcome::LoopOutcome;
use crate::state::loop_state::LoopState;
use crate::thread::loop_answer::LoopAnswer;
use crate::thread::loop_control::{LoopControl, LoopModelRefresh};
use crate::thread::loop_error::LoopError;
use crate::thread::loop_holds::LoopHolds;
use crate::thread::loop_loaded::LoopLoaded;
use crate::thread::loop_pace_taken::LoopPaceTaken;
use crate::thread::loop_pause_reason::LoopPauseReason;
use crate::thread::loop_sent_command::LoopSentCommand;
use crate::thread::loop_step::LoopStep;
use crate::thread::loop_step_taken::LoopStepTaken;
use crate::timing::loop_spans::LoopSpans;
use crate::timing::loop_tick_times::LoopTickTimes;
use crate::timing::loop_timing_window::LoopTimingWindow;

/// Ticks the thread may fall behind before the clock drops the lost time; a quarter second at the default rate.
const MOST_BEHIND: u64 = 25;

/// Wait of a paused thread for the next control before checking whether to stop.
const PAUSED_WAIT: Duration = Duration::from_millis(10);

/// Game loop stepping the game state on its own thread at its clock's rate, or a fast-forwarded replay's ticks back to
/// back until its end. Each tick it sleeps until due, takes loop controls and commands, steps, publishes the frame,
/// refreshes its subscribed models and queues events. Named holds pause it, steps advance it a number of ticks under
/// them, and snapshots and subscriptions read it between ticks. A step fault stops it with a logged status. Sessions
/// can replay recorded commands, waiting to be supplied those their log does not hold, be witnessed and start held.
/// Dropping it stops and joins the thread.
pub struct GameLoop<S: LoopState> {
  sender: Sender<LoopSentCommand<S>>,
  control: Sender<LoopControl<S>>,
  snapshots: Arc<LoopSnapshots<S::Frame>>,
  events: Arc<LoopEvents<S::Event>>,
  /// Replayed session's end tick in its last part, which the start log and a refused live command name;
  /// `None` for live sessions.
  replay_end: Option<u64>,
  /// Tick below which steps replay the recorded session, which the loop thread sets: every tick while the replay runs,
  /// those before its end once it ended, and none after a load of the live session that follows.
  replayed: Arc<AtomicU64>,
  /// Whether the replay's ticks step back to back.
  is_fast_forward: bool,
  is_stopping: Arc<AtomicBool>,
  handle: Option<JoinHandle<()>>,
}

impl<S: LoopState> GameLoop<S> {
  /// Starts stepping `stepper` from its next tick on `clock`, publishing its current frame at once; `session` sets
  /// command source and observer. A state that has not begun (`LoopState::has_begun`) is stepped once before this
  /// returns, so no caller reads, holds or commands it unfinished.
  ///
  /// # Errors
  ///
  /// Returns an error when the thread cannot start, or for a replay that acts at the first tick of a state not begun.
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

    // Every span named from the start, before any is timed.
    snapshots.set_timings(window.get_timings());

    let handle: JoinHandle<()> = thread::Builder::new().name(String::from("xrf-game-loop")).spawn({
      let outlets: LoopOutlets<S> = LoopOutlets {
        snapshots: Arc::clone(&snapshots),
        events: Arc::clone(&events),
        waker,
      };
      let is_stopping: Arc<AtomicBool> = Arc::clone(&is_stopping);
      let thread: LoopThread<S> = LoopThread {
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

      // Before the thread starts, so the pace a held session starts in is read from the loop's first moment.
      outlets.snapshots.set_pace(thread.find_pace());

      move || thread.run(&receiver, &controls, &outlets, &is_stopping)
    })?;

    // Disconnected once the state began, or once the loop stopped, its fault then in the status.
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

  /// Returns whether a live command sent now would be dropped because the replay has not ended.
  pub fn is_replaying(&self) -> bool {
    self.replayed.load(Ordering::Acquire) == u64::MAX
  }

  /// Returns whether step `tick`, stepping from that tick, replays the recorded session: what it did was done when
  /// the session was recorded, whenever presentation plays it. `false` when not replaying.
  pub fn is_replayed(&self, tick: u64) -> bool {
    tick < self.replayed.load(Ordering::Acquire)
  }

  /// Returns whether step `tick` replays the recorded session fast-forwarded, stepped as soon as the last one ended
  /// rather than at its instant: presentation plays many such ticks in one frame. `false` when not replaying.
  pub fn is_fast_forwarded(&self, tick: u64) -> bool {
    self.is_fast_forward && self.is_replayed(tick)
  }

  /// Sends `command` for the next tick. It is refused while replaying (`is_replaying`) or after the thread stopped.
  /// Outcomes are not returned. All live senders go through this, `send_answered` or `send_past_holds`.
  ///
  /// # Errors
  ///
  /// Returns why the command is refused; it is dropped.
  pub fn send(&self, command: S::Command) -> Result<(), LoopError> {
    self.send_sent(LoopSentCommand { command, reply: None })
  }

  /// Sends `command` as `send_answered` does, for the next tick to take whatever holds the loop, now or by then: a loop
  /// held ticks that once under its holds, which stand after it. The tick takes it after every command sent before.
  ///
  /// # Errors
  ///
  /// Returns why the command is refused, as `send` does; it is dropped.
  pub fn send_past_holds(&self, command: S::Command) -> Result<Receiver<LoopAnswer<S::Error>>, LoopError> {
    self.check_live()?;

    let (reply, answer) = mpsc::channel::<LoopAnswer<S::Error>>();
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

  /// Sends `command` as `send` does; the taking tick replies with its tick and the outcome after its step, before its
  /// frame. No reply comes if the thread stops first.
  ///
  /// # Errors
  ///
  /// Returns why the command is refused, as `send` does; it is dropped.
  pub fn send_answered(&self, command: S::Command) -> Result<Receiver<LoopAnswer<S::Error>>, LoopError> {
    let (reply, answer) = mpsc::channel::<LoopAnswer<S::Error>>();

    self.send_sent(LoopSentCommand {
      command,
      reply: Some(reply),
    })?;

    Ok(answer)
  }

  /// Supplies `command` to the replay waiting for it (`LoopSnapshots::get_awaited`): the tick the loop stands at takes
  /// it, once no hold keeps the loop still, and replies as `send_answered` does. No reply comes if the thread stops
  /// first or the replay waits for none.
  pub fn supply(&self, command: S::Command) -> Receiver<LoopAnswer<S::Error>> {
    let (reply, answer) = mpsc::channel::<LoopAnswer<S::Error>>();

    self.send_control(LoopControl::Supply(LoopSentCommand {
      command,
      reply: Some(reply),
    }));

    answer
  }

  /// Faults the loop where it stands for `error`, for a replay whose awaited command cannot be supplied.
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

  /// Returns the published frames and status.
  pub fn get_snapshots(&self) -> &Arc<LoopSnapshots<S::Frame>> {
    &self.snapshots
  }

  /// Returns the pending step events.
  pub fn get_events(&self) -> &Arc<LoopEvents<S::Event>> {
    &self.events
  }

  /// Holds the loop for `reason` before its next tick until released; commands wait for the next tick. A step `reason`
  /// asked ends at once; others' steps continue. The new pace is published, then replied with any ended step; no reply
  /// comes after the thread stopped.
  pub fn pause(&self, reason: LoopPauseReason) -> Receiver<LoopPaceTaken> {
    let (reply, answer) = mpsc::channel::<LoopPaceTaken>();

    self.send_control(LoopControl::Pause { reason, reply });

    answer
  }

  /// Releases the hold for `reason` and its step, if any; with no holds left the loop ticks again one tick from now,
  /// dropping the held time. Replies as `pause` does.
  pub fn resume(&self, reason: LoopPauseReason) -> Receiver<LoopPaceTaken> {
    let (reply, answer) = mpsc::channel::<LoopPaceTaken>();

    self.send_control(LoopControl::Resume { reason, reply });

    answer
  }

  /// Runs `ticks` ticks, at least one, at the loop's rate under all holds, then holds for `reason`, which holds from
  /// the start. A new step replaces a running one, and a held loop's first tick is due one tick after. The pace is
  /// published before the reply.
  pub fn step(&self, reason: LoopPauseReason, ticks: u64) -> Receiver<LoopStepTaken> {
    let (reply, answer) = mpsc::channel::<LoopStepTaken>();

    self.send_control(LoopControl::Step { reason, ticks, reply });

    answer
  }

  /// Reads the state with `read` between ticks, paused or not, replying on the receiver and waking the session's waker
  /// so the reader need not wait for a frame. No reply comes after the thread stopped.
  pub fn snapshot<R: Send + 'static>(&self, read: impl FnOnce(&LoopStepper<S>) -> R + Send + 'static) -> Receiver<R> {
    let (reply, answer) = mpsc::channel::<R>();

    self.send_control(LoopControl::Snapshot(Box::new(move |stepper: &LoopStepper<S>| {
      let _ = reply.send(read(stepper));
    })));

    answer
  }

  /// Subscribes to a model of the state `read` builds, kept fresh on the loop thread until the returned handle drops:
  /// built when the subscription arrives, held or not, then again after a published frame or a load only when the
  /// read's key changed or the state was put back from outside, by a load or a round trip. Subscriptions change no
  /// state and reach neither the observer nor a recording.
  pub fn subscribe<R: LoopModelRead<S>>(&self, read: R) -> LoopSubscription<R::Model> {
    let subscription: LoopSubscription<R::Model> = LoopSubscription::new();

    self.send_control(LoopControl::Subscribe(subscription.create_refresh(read)));

    subscription
  }

  /// Replaces the state between ticks with what `load` makes of it and moves the loop to `tick`, the tick it was saved
  /// at, publishing its frame and pace, tells the observer, so a recording keeps the load, and replies with what `load`
  /// made. The loop's holds stay as they were, but a step running ends, as the tick it ran to was counted on the state
  /// replaced. A replay refuses a load of its own until it ends, as it takes only the loads its recording did. No reply
  /// comes after the thread stopped.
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
    // A thread that stopped takes nothing more, and a snapshot's receiver then answers none.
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

/// Records how the thread ended, however it ends, and wakes its reader: a panic is a fault, anything else a stop,
/// unless a fault was recorded first.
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
  stepper: LoopStepper<S>,
  clock: LoopClock,
  /// Current named holds; the loop ticks only with none, while a step runs or for a command sent past them.
  holds: LoopHolds,
  /// Step running under the holds, if any.
  step: Option<LoopStep>,
  /// Commands the next tick takes whatever holds the loop.
  past_holds: Vec<LoopSentCommand<S>>,
  /// Sender `GameLoop::start` waits on, dropped after the first tick of a state that had not begun or with the thread.
  begun: Option<Sender<()>>,
  /// Recorded session being replayed, until its end.
  replay: Option<LoopReplay<S>>,
  /// Tick below which steps replay, shared with the handle (`GameLoop::is_replayed`).
  replayed: Arc<AtomicU64>,
  /// Whether the replay's ticks step back to back, each due as the last ends.
  is_fast_forward: bool,
  observer: Option<Box<dyn LoopObserver<S>>>,
  /// Check taking the state out and putting it back after each step.
  round_trip: Option<Box<dyn LoopRoundTrip<S>>>,
  /// Commands the next tick takes, kept across ticks, so a tick allocates nothing for them once these have grown.
  commands: LoopTickCommands<S>,
  /// Whether the replay waits to be supplied the next command of the tick it stands at.
  is_awaiting: bool,
  /// Refreshes of the models subscribed to, in arrival order; one whose handle dropped goes the next time it runs.
  subscriptions: Vec<LoopModelRefresh<S>>,
  /// Current tick's times, overwritten each tick.
  times: LoopTickTimes,
  /// Tick time aggregates, published each tick beside the pace.
  window: LoopTimingWindow,
}

impl<S: LoopState> LoopThread<S> {
  fn run(
    mut self,
    receiver: &Receiver<LoopSentCommand<S>>,
    controls: &Receiver<LoopControl<S>>,
    outlets: &LoopOutlets<S>,
    is_stopping: &AtomicBool,
  ) {
    let mut ending: LoopEnding<'_, S> = LoopEnding {
      outlets,
      tick: self.stepper.get_time().tick,
    };

    // Each frame draws the latest tick, so background work, of this process or another, must not delay one.
    if !ThreadPriority::AboveNormal.set_for_current_thread() {
      log::debug!("Game loop runs at normal priority");
    }

    while !is_stopping.load(Ordering::Acquire) {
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

      // A sleep rather than a timed receive, whose wait on Windows is coarser; what arrives is only taken at a tick's
      // start anyway.
      if due > now {
        thread::sleep(due - now);
      }

      for control in controls.try_iter() {
        self.take(control, outlets);
      }

      if self.is_held() {
        continue;
      }

      // A load the recording took here is put in place before the tick's commands, as it was when recorded.
      if let Err(error) = self.take_replayed_restores(outlets) {
        let tick: u64 = self.stepper.get_time().tick;

        log::error!("Game loop's replayed load at tick {tick} failed and it steps no further: {error}");
        outlets.snapshots.end(LoopStatus::Faulted {
          tick,
          message: error.to_string(),
        });

        break;
      }

      // The tick's work from its commands to its observer, the sleep before it left out.
      xrf_profiler::scope!("loop tick");

      // Read only into the tick's times, which nothing the state steps by ever reads.
      let started: Instant = Instant::now();

      self.times.lateness = started.saturating_duration_since(due);

      let from: u64 = self.stepper.get_time().tick;
      let is_past_holds: bool = !self.past_holds.is_empty();

      if let Some(awaited) = self.gather(from, receiver) {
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
        Ok(events) => outlets.events.push(from, events),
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

      // Before the frame and the observer, so both see what came back; on what did not come back whole no step runs.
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

      // A fast-forwarded tick is due as it ends, so its frame stands at the moment it is drawn and the loop's clock
      // runs on from there once the replay ends.
      if is_fast {
        self.clock.slip(tick, Instant::now());
      }

      // No frame shows a state its first tick left unfinished; the start waiting on it returns as the thread ends.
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

      // The pace is set before dropping the sender releases the waiting start.
      if let Some(begun) = self.begun.take() {
        log::info!("Game loop's state began at tick {tick}");
        outlets.snapshots.set_pace(self.find_pace());
        drop(begun);
      }

      // The step's last frame is published before its pace says it holds still there.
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

      outlets.wake();

      if let Some(observer) = &mut self.observer {
        xrf_profiler::scope!("loop observer");
        observer.on_step(&self.stepper);
      }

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

  /// Collects the commands `tick` takes with their reply channels: live arrivals, or while replaying, the log's
  /// commands for the tick with no reply, dropping live ones so their receivers get no answer. Returns the name of one
  /// the log does not hold, at which it stops, gathering on from there once the one supplied was added; `None` once the
  /// tick has them all.
  fn gather(&mut self, tick: u64, receiver: &Receiver<LoopSentCommand<S>>) -> Option<String> {
    if let Some(replay) = &mut self.replay {
      if !replay.is_ended(tick) {
        receiver.try_iter().for_each(drop);

        for command in replay.take_at(tick) {
          self.commands.push(LoopSentCommand { command, reply: None });
        }

        return replay.take_awaited(tick);
      }

      log::info!("Game loop replayed its recorded session to tick {tick} and takes live commands from here");
      self.replay = None;
      self.replayed.store(tick, Ordering::Release);
    }

    for sent in receiver.try_iter().chain(self.past_holds.drain(..)) {
      self.commands.push(sent);
    }

    None
  }

  /// Puts in place each load the replay's recording took where the part replaying ends, at the tick the loop stands
  /// at, as `take` puts a live one.
  ///
  /// # Errors
  ///
  /// Returns the load's error: the state it read is not what the recording loaded, so the replay cannot follow it.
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

  /// Takes over from a load put in place at tick `from`, now at tick `to`: a step running stops, the clock runs on from
  /// `to`, the frame and pace are published, the subscribed models refreshed and the observer sees the state loaded.
  fn finish_restore(&mut self, from: u64, to: u64, outlets: &LoopOutlets<S>) {
    match self.step.take() {
      Some(step) => log::info!(
        "Game loop restored at tick {to}, from tick {from}, its step to tick {} stopped",
        step.until
      ),
      None => log::info!("Game loop restored at tick {to}, from tick {from}"),
    }

    // The next tick falls due a step from now, from the tick restored.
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

  /// Ends the step `reason` asked, if any, returning its target tick; the asker's pause or resume takes the loop back.
  fn end_step(&mut self, reason: LoopPauseReason) -> Option<u64> {
    let step: LoopStep = self.step.filter(|step| step.reason == reason)?;

    self.step = None;

    Some(step.until)
  }

  /// Returns whether the loop is still: a hold exists, no step runs, no command was sent past it, and the state has
  /// begun.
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

  /// Takes one loop control. Pace changes are published before replying and the asker is woken afterwards, since a held
  /// loop publishes no waking frame; snapshot readers and subscribers likewise.
  fn take(&mut self, control: LoopControl<S>, outlets: &LoopOutlets<S>) {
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
        // An asker that stopped waiting needs no answer.
        let _ = reply.send(LoopPaceTaken { pace, ended_step });
      }
      LoopControl::Resume { reason, reply } => {
        let was_held: bool = self.is_held();

        if self.holds.release(reason) {
          log::info!("Game loop let go by {reason} at tick {tick}");
        }

        // Letting go the hold a step was asked by ends the step too: its asker wants the loop to move on its own.
        let ended_step: Option<u64> = self.end_step(reason);

        if was_held && !self.is_held() {
          log::info!("Game loop resumed at tick {tick}");
          // The next tick falls due a step from now, as though the pause never was.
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
          // The step's first tick falls due a tick from now, the time held given up.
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
          // The live session no longer stands on the replay's ticks, so no step from here was replayed.
          self.replayed.store(0, Ordering::Release);
          self.finish_restore(tick, to, outlets);
        }

        (loaded.answer)();
      }
      LoopControl::SendPastHolds(sent) => {
        if self.is_held() {
          // The tick falls due a step from now, the time held given up.
          self.clock.slip(tick, Instant::now());
        }

        self.past_holds.push(sent);
        outlets.snapshots.set_pace(self.find_pace());
      }
      // One no replay waits for is dropped, its sender answered by nobody.
      LoopControl::Supply(sent) => {
        if self.is_awaiting {
          self.commands.push(sent);
          self.is_awaiting = false;
          outlets.snapshots.set_awaited(None);
          // The tick falls due a step from now, the time waited given up.
          self.clock.slip(tick, Instant::now());
        }
      }
    }

    outlets.wake();
  }
}

/// Commands one tick takes, with optional reply channels and the state's outcomes; emptied by each tick.
struct LoopTickCommands<S: LoopState> {
  commands: Vec<S::Command>,
  replies: Vec<Option<Sender<LoopAnswer<S::Error>>>>,
  outcomes: Vec<LoopOutcome<S::Error>>,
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
  /// Adds a command, its sender answered once the tick took it.
  fn push(&mut self, LoopSentCommand { command, reply }: LoopSentCommand<S>) {
    self.commands.push(command);
    self.replies.push(reply);
  }

  /// Replies each command `tick` took with its outcome, in order, where the sender listens, and logs each refusal; then
  /// clears replies and outcomes for the next tick.
  fn answer(&mut self, tick: u64) {
    for (reply, outcome) in self.replies.drain(..).zip(self.outcomes.drain(..)) {
      if let LoopOutcome::Refused(refusal) = &outcome {
        log::info!("Game loop refused a command at tick {tick}: {refusal}");
      }

      // A sender that stopped listening needs no answer.
      if let Some(reply) = reply {
        let _ = reply.send(LoopAnswer { tick, outcome });
      }
    }
  }
}
