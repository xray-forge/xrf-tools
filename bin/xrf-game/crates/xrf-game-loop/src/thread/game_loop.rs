use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

use xrf_error::{XrfError, XrfResult};

use crate::clock::loop_clock::LoopClock;
use crate::loop_stepper::LoopStepper;
use crate::model::loop_model_read::LoopModelRead;
use crate::model::loop_subscription::LoopSubscription;
use crate::record::loop_replay::LoopReplay;
use crate::record::loop_session::LoopSession;
use crate::snapshot::loop_events::LoopEvents;
use crate::snapshot::loop_snapshots::LoopSnapshots;
use crate::state::loop_state::LoopState;
use crate::thread::loop_control::LoopControl;
use crate::thread::loop_error::LoopError;
use crate::thread::loop_holds::LoopHolds;
use crate::thread::loop_loaded::LoopLoaded;
use crate::thread::loop_outlets::LoopOutlets;
use crate::thread::loop_pace_taken::LoopPaceTaken;
use crate::thread::loop_pause_reason::LoopPauseReason;
use crate::thread::loop_reply::LoopReply;
use crate::thread::loop_sent_command::LoopSentCommand;
use crate::thread::loop_step_taken::LoopStepTaken;
use crate::thread::loop_thread::LoopThread;
use crate::thread::loop_tick_commands::LoopTickCommands;
use crate::timing::loop_tick_times::LoopTickTimes;
use crate::timing::loop_timing_window::LoopTimingWindow;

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

    for reason in paused_by {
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
        outlets,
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
      snapshots.set_pace(thread.find_pace());

      move || thread.run(&controls, &is_stopping)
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

    self.snapshots.fault(tick, error.to_string());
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
