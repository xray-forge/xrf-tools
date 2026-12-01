use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::task::Waker;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use xrf_error::XrfResult;

use crate::clock::loop_clock::LoopClock;
use crate::feed::loop_events::LoopEvents;
use crate::feed::loop_feed::LoopFeed;
use crate::feed::loop_frame::LoopFrame;
use crate::feed::loop_pace::LoopPace;
use crate::feed::loop_status::LoopStatus;
use crate::loop_stepper::LoopStepper;
use crate::record::loop_command_log::LoopCommandLog;
use crate::record::loop_session::LoopSession;
use crate::record::loop_witness::LoopWitness;
use crate::state::loop_outcome::LoopOutcome;
use crate::state::loop_state::LoopState;
use crate::thread::loop_answer::LoopAnswer;
use crate::thread::loop_control::LoopControl;
use crate::thread::loop_holds::LoopHolds;
use crate::thread::loop_pace_taken::LoopPaceTaken;
use crate::thread::loop_pause_reason::LoopPauseReason;
use crate::thread::loop_refusal::LoopRefusal;
use crate::thread::loop_sent_command::LoopSentCommand;
use crate::thread::loop_step::LoopStep;
use crate::thread::loop_step_taken::LoopStepTaken;
use crate::timing::loop_spans::LoopSpans;
use crate::timing::loop_tick_times::LoopTickTimes;
use crate::timing::loop_timing_window::LoopTimingWindow;

/// Ticks the thread may fall behind its clock, a quarter of a second at the default rate, before the clock gives up
/// that time rather than stepping through it all at once.
const MOST_BEHIND: u64 = 25;

/// How long a paused thread waits for the next control before looking whether it should stop.
const PAUSED_WAIT: Duration = Duration::from_millis(10);

/// The game loop: the game state stepped on its own thread at its clock's rate. It sleeps to each tick's instant,
/// takes what the game asked of the loop and the commands that arrived, steps, publishes the frame and queues the
/// step's events. It may be held still by named holds and stepped a number of ticks under them, its pace published
/// beside its frames, and read between two ticks held or not. A step's fault stops it, once logged, its status saying
/// why. Its session may replay a recorded one's commands at the ticks that took them, be watched by a witness as it
/// steps, and start held. Dropping it stops the thread and waits for it.
pub struct GameLoop<S: LoopState> {
  sender: Sender<LoopSentCommand<S>>,
  control: Sender<LoopControl<S>>,
  feed: Arc<LoopFeed<S::Frame>>,
  events: Arc<LoopEvents<S::Event>>,
  /// The tick a replayed session ends at; none for a loop that takes live commands from its start.
  replay_end: Option<u64>,
  is_stopping: Arc<AtomicBool>,
  handle: Option<JoinHandle<()>>,
}

impl<S: LoopState> GameLoop<S> {
  /// Starts stepping `stepper` from the tick after its own, by `clock`, its present frame published at once; its
  /// commands come and its steps are watched as `session` sets.
  ///
  /// # Errors
  ///
  /// Returns why the thread cannot be started.
  pub fn start(stepper: LoopStepper<S>, clock: LoopClock, session: LoopSession<S>) -> XrfResult<Self> {
    let LoopSession {
      replay,
      witness,
      waker,
      paused_by,
    } = session;
    let replay_end: Option<u64> = replay.as_ref().map(LoopCommandLog::get_end);
    let (sender, receiver) = mpsc::channel::<LoopSentCommand<S>>();
    let (control, controls) = mpsc::channel::<LoopControl<S>>();
    let feed: Arc<LoopFeed<S::Frame>> = Arc::new(LoopFeed::default());
    let events: Arc<LoopEvents<S::Event>> = Arc::new(LoopEvents::default());
    let is_stopping: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let mut holds: LoopHolds = LoopHolds::default();
    let window: LoopTimingWindow = LoopTimingWindow::new(S::SPANS, clock.get_step());

    if let Some(reason) = paused_by {
      holds.hold(reason);
      log::info!("Game loop starts held at tick {} by {reason}", stepper.get_time().tick);
    }

    feed.publish(clock.get_instant(stepper.get_time().tick), stepper.get_frame());
    // Every span named from the start, before any is timed.
    feed.set_timings(window.get_timings());

    let handle: JoinHandle<()> = thread::Builder::new().name(String::from("xrf-game-loop")).spawn({
      let outlets: LoopOutlets<S> = LoopOutlets {
        feed: Arc::clone(&feed),
        events: Arc::clone(&events),
        waker,
      };
      let is_stopping: Arc<AtomicBool> = Arc::clone(&is_stopping);
      let thread: LoopThread<S> = LoopThread {
        stepper,
        clock,
        holds,
        step: None,
        replay,
        witness,
        times: LoopTickTimes::new(S::SPANS.len()),
        window,
      };

      // Before the thread starts, so the pace a held session starts in is read from the loop's first moment.
      outlets.feed.set_pace(thread.find_pace());

      move || thread.run(&receiver, &controls, &outlets, &is_stopping)
    })?;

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
      feed,
      events,
      replay_end,
      is_stopping,
      handle: Some(handle),
    })
  }

  /// The tick the session it replays ends at, from which it takes live commands; none where it replays nothing.
  pub fn get_replay_end(&self) -> Option<u64> {
    self.replay_end
  }

  /// Whether a live command sent now is let go: it replays a recorded session whose end its latest frame has not
  /// reached. A command sent as the replay ends may be taken though this says it is let go, never the other way round,
  /// as the tick that takes it comes after the latest frame.
  pub fn is_replaying(&self) -> bool {
    self
      .replay_end
      .is_some_and(|end| self.feed.get_latest().is_none_or(|frame| frame.tick < end))
  }

  /// Sends `command` for the next tick to take, answering why it will not where it will not: a replay lets it go until
  /// its end (`is_replaying`), or the thread stopped. What the state makes of it is not answered. Every live sender
  /// goes through here or `send_answered`, so none decides that itself.
  ///
  /// # Errors
  ///
  /// Returns why the command is not taken; it is dropped.
  pub fn send(&self, command: S::Command) -> Result<(), LoopRefusal> {
    self.send_sent(LoopSentCommand { command, reply: None })
  }

  /// Sends `command` as `send` does, the tick that takes it answering on the receiver with that tick and what the state
  /// made of it, taken or refused with its reason; none comes once the thread stopped before taking it, and the
  /// receiver then says it never will. The answer is sent after the tick's step, before its frame is published.
  ///
  /// # Errors
  ///
  /// Returns why the command is not taken, as `send` does; it is dropped.
  pub fn send_answered(&self, command: S::Command) -> Result<Receiver<LoopAnswer<S::Refusal>>, LoopRefusal> {
    let (reply, answer) = mpsc::channel::<LoopAnswer<S::Refusal>>();

    self.send_sent(LoopSentCommand {
      command,
      reply: Some(reply),
    })?;

    Ok(answer)
  }

  /// Sends `sent` unless a replay lets it go or the thread stopped.
  fn send_sent(&self, sent: LoopSentCommand<S>) -> Result<(), LoopRefusal> {
    if let Some(end) = self.replay_end
      && self.is_replaying()
    {
      return Err(LoopRefusal::Replaying { end });
    }

    self.sender.send(sent).map_err(|_| LoopRefusal::Stopped)
  }

  /// The frames it publishes and whether it still steps.
  pub fn get_feed(&self) -> &Arc<LoopFeed<S::Frame>> {
    &self.feed
  }

  /// The events its steps told, waiting to be taken.
  pub fn get_events(&self) -> &Arc<LoopEvents<S::Event>> {
    &self.events
  }

  /// Holds the loop still for `reason` before its next tick, until that hold is let go; commands sent meanwhile wait
  /// for the next tick it takes. A step `reason` asked ends where it stands, as its asker wants the loop still now; a
  /// step another asked goes on under it. Its pace once taken is answered on the receiver with the step it ended, and
  /// published before; none comes once the thread stopped.
  pub fn pause(&self, reason: LoopPauseReason) -> Receiver<LoopPaceTaken> {
    let (reply, answer) = mpsc::channel::<LoopPaceTaken>();

    self.send_control(LoopControl::Pause { reason, reply });

    answer
  }

  /// Lets go the hold for `reason`, and the step it asked, where one runs; once no hold stands the loop ticks again a
  /// tick after now, the time held given up rather than stepped through. Its pace once taken is answered as `pause`'s.
  pub fn resume(&self, reason: LoopPauseReason) -> Receiver<LoopPaceTaken> {
    let (reply, answer) = mpsc::channel::<LoopPaceTaken>();

    self.send_control(LoopControl::Resume { reason, reply });

    answer
  }

  /// Ticks `ticks` ticks, at least one, at the loop's rate under every hold standing, counted from the tick that takes
  /// it, then holds the loop still for `reason`, which holds it from the start; a step asked while one runs replaces
  /// it. A held loop's first tick falls due a tick after the step is taken. How it was taken is answered on the
  /// receiver, its pace published before.
  pub fn step(&self, reason: LoopPauseReason, ticks: u64) -> Receiver<LoopStepTaken> {
    let (reply, answer) = mpsc::channel::<LoopStepTaken>();

    self.send_control(LoopControl::Step { reason, ticks, reply });

    answer
  }

  /// Reads the state with `read` between two ticks, paused or not, its answer on the receiver, and wakes the session's
  /// waker once it is sent, so its reader need not wait for the next frame; none comes once the thread stopped, and
  /// the receiver then says it never will.
  pub fn snapshot<R: Send + 'static>(&self, read: impl FnOnce(&LoopStepper<S>) -> R + Send + 'static) -> Receiver<R> {
    let (reply, answer) = mpsc::channel::<R>();

    self.send_control(LoopControl::Snapshot(Box::new(move |stepper: &LoopStepper<S>| {
      let _ = reply.send(read(stepper));
    })));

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

/// Where the loop's thread puts what it publishes: the frames and status, and the events; and whom it wakes to them.
struct LoopOutlets<S: LoopState> {
  feed: Arc<LoopFeed<S::Frame>>,
  events: Arc<LoopEvents<S::Event>>,
  waker: Option<Waker>,
}

impl<S: LoopState> LoopOutlets<S> {
  /// Wakes whoever reads what was just put out, where the session named one.
  fn wake(&self) {
    if let Some(waker) = &self.waker {
      waker.wake_by_ref();
    }
  }
}

/// Notes how the thread ended once it does, however it does, and wakes its reader to it: a panic is a fault, and
/// anything else a stop, unless a fault was noted first.
struct LoopEnding<'a, S: LoopState> {
  outlets: &'a LoopOutlets<S>,
  tick: u64,
}

impl<S: LoopState> Drop for LoopEnding<'_, S> {
  fn drop(&mut self) {
    self.outlets.feed.end(if thread::panicking() {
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

/// What the loop's thread keeps between ticks.
struct LoopThread<S: LoopState> {
  stepper: LoopStepper<S>,
  clock: LoopClock,
  /// The named holds standing; the loop ticks only while none does, or while a step runs.
  holds: LoopHolds,
  /// The step running under the holds, none while none does.
  step: Option<LoopStep>,
  /// The recorded session being stepped again, until its end.
  replay: Option<LoopCommandLog<S::Command>>,
  witness: Option<Box<dyn LoopWitness<S>>>,
  /// The tick being timed, written over every tick.
  times: LoopTickTimes,
  /// What the ticks' times come to, published every tick beside the pace.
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
    // Kept across ticks, so a tick allocates nothing for its commands once these have grown.
    let mut commands: LoopTickCommands<S> = LoopTickCommands::default();

    while !is_stopping.load(Ordering::Acquire) {
      if self.is_held() {
        match controls.recv_timeout(PAUSED_WAIT) {
          Ok(control) => self.take(control, outlets),
          Err(RecvTimeoutError::Timeout) => {}
          Err(RecvTimeoutError::Disconnected) => break,
        }

        continue;
      }

      let due: Instant = self.clock.get_instant(self.stepper.get_time().tick + 1);
      let now: Instant = Instant::now();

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

      // The tick's work from its commands to its witness, the sleep before it left out.
      xrf_profiler::scope!("loop tick");

      // Read only into the tick's times, which nothing the state steps by ever reads.
      let started: Instant = Instant::now();

      self.times.lateness = started.saturating_duration_since(due);

      let from: u64 = self.stepper.get_time().tick;

      self.gather(from, receiver, &mut commands);

      if let Some(witness) = &mut self.witness {
        witness.see_commands(from, &commands.commands);
      }

      let LoopTickCommands {
        commands: taken,
        outcomes,
        ..
      } = &mut commands;
      let stepping: Instant = Instant::now();
      let spans: LoopSpans<'_> = LoopSpans::timed(&mut self.times.spans);
      let stepped: XrfResult<Vec<S::Event>> = self
        .stepper
        .step_answered(taken.drain(..), spans, |outcome| outcomes.push(outcome));

      self.times.step = stepping.elapsed();
      commands.answer(from);

      match stepped {
        Ok(events) => outlets.events.push(from, events),
        Err(error) => {
          log::error!("Game loop faulted at tick {from} and steps no further: {error}");
          outlets.feed.end(LoopStatus::Faulted {
            tick: from,
            message: error.to_string(),
          });

          break;
        }
      }

      let tick: u64 = self.stepper.get_time().tick;

      ending.tick = tick;

      let framing: Instant = Instant::now();
      let frame: LoopFrame<S::Frame> = self.stepper.get_frame();

      self.times.frame = framing.elapsed();
      outlets.feed.publish(self.clock.get_instant(tick), frame);

      // The step's last frame is published before its pace says it holds still there.
      if let Some(step) = self.step
        && tick >= step.until
      {
        self.step = None;
        self.holds.hold(step.reason);
        log::info!("Game loop paused at tick {tick} by {}, its step done", step.reason);
        outlets.feed.set_pace(self.find_pace());
      }

      outlets.wake();

      if let Some(witness) = &mut self.witness {
        xrf_profiler::scope!("loop witness");
        witness.see_step(&self.stepper);
      }

      let now: Instant = Instant::now();

      self.times.tick = now.saturating_duration_since(started);
      self.window.record(&self.times);
      outlets.feed.set_timings(self.window.get_timings());

      let behind: u64 = self.clock.get_tick_at(now).saturating_sub(tick);

      if behind > MOST_BEHIND {
        log::warn!("Game loop fell {behind} ticks behind its clock, which gives that time up");
        self.clock.slip(tick, now);
      }
    }

    log::info!("Game loop stopped at tick {}", self.stepper.get_time().tick);
  }

  /// Gathers the commands `tick` takes into `commands`, each beside where it is answered: the live ones that arrived,
  /// or, while a recorded session is replayed, the ones its log holds for the tick, answered to nobody, the live ones
  /// let go with their replies, whose receivers then say no answer comes.
  fn gather(&mut self, tick: u64, receiver: &Receiver<LoopSentCommand<S>>, commands: &mut LoopTickCommands<S>) {
    if let Some(replay) = &mut self.replay {
      if tick < replay.get_end() {
        receiver.try_iter().for_each(drop);

        for command in replay.take_at(tick) {
          commands.push(command, None);
        }

        return;
      }

      log::info!("Game loop replayed its recorded session to tick {tick} and takes live commands from here");
      self.replay = None;
    }

    for LoopSentCommand { command, reply } in receiver.try_iter() {
      commands.push(command, reply);
    }
  }

  /// Ends the step `reason` asked, where one runs, answering the tick it was to run to: a pause or a resume by the
  /// step's own asker is that asker taking the loop back, held where it stands or running on its own.
  fn end_step(&mut self, reason: LoopPauseReason) -> Option<u64> {
    let step: LoopStep = self.step.filter(|step| step.reason == reason)?;

    self.step = None;

    Some(step.until)
  }

  /// Whether the loop stands still: a hold stands and no step runs under it.
  fn is_held(&self) -> bool {
    !self.holds.is_empty() && self.step.is_none()
  }

  /// How the loop moves now, as the feed publishes it.
  fn find_pace(&self) -> LoopPace {
    match self.step {
      Some(step) => LoopPace::Stepping {
        until: step.until,
        holds: self.holds.list(),
      },
      None if self.holds.is_empty() => LoopPace::Running,
      None => LoopPace::Paused {
        tick: self.stepper.get_time().tick,
        holds: self.holds.list(),
      },
    }
  }

  /// Takes one of the game's asks of the loop. A change of pace is published before it is answered, and its asker woken
  /// once it is, as a held loop publishes no frame that would wake it; so is a snapshot's reader.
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

        outlets.feed.set_pace(pace.clone());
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

        outlets.feed.set_pace(pace.clone());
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
        outlets.feed.set_pace(self.find_pace());
        let _ = reply.send(LoopStepTaken { from: tick, until });
      }
      LoopControl::Snapshot(read) => read(&self.stepper),
    }

    outlets.wake();
  }
}

/// The commands one tick takes, each beside where it is answered (none where its sender does not listen), and what the
/// state made of each; kept by the thread across ticks and emptied by each.
struct LoopTickCommands<S: LoopState> {
  commands: Vec<S::Command>,
  replies: Vec<Option<Sender<LoopAnswer<S::Refusal>>>>,
  outcomes: Vec<LoopOutcome<S::Refusal>>,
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
  /// Adds `command`, answered on `reply` where there is one.
  fn push(&mut self, command: S::Command, reply: Option<Sender<LoopAnswer<S::Refusal>>>) {
    self.commands.push(command);
    self.replies.push(reply);
  }

  /// Answers each command `tick` took with what the state made of it, in the order taken, where its sender listens,
  /// and logs each refusal, which no sender may hear; the replies and outcomes are left empty for the next tick.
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
