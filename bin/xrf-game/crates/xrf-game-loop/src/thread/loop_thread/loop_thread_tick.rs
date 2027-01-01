use std::sync::atomic::Ordering;
use std::sync::mpsc::Sender;
use std::time::Instant;

use xrf_error::XrfResult;

use crate::snapshot::loop_frame::LoopFrame;
use crate::state::loop_state::LoopState;
use crate::thread::loop_sent_command::LoopSentCommand;
use crate::thread::loop_step::LoopStep;
use crate::thread::loop_thread::LoopThread;
use crate::thread::loop_tick_commands::LoopTickCommands;
use crate::timing::loop_spans::LoopSpans;

impl<S: LoopState> LoopThread<S> {
  /// Ticks the thread may fall behind before the clock drops the lost time: 0.25 s at the default rate.
  const MOST_BEHIND: u64 = 25;

  /// Runs the tick that was due at `due`: takes its loads and commands, steps, publishes the frame and tells the
  /// observer. `is_fast` marks a replay's tick that follows the last one at once.
  ///
  /// A replay that lacks one of the tick's commands waits for it instead, and the next call goes on with the tick.
  ///
  /// # Errors
  ///
  /// Returns why the loop cannot step on.
  pub(super) fn tick(&mut self, due: Instant, is_fast: bool) -> Result<(), String> {
    // A replayed load is put in place before the tick's commands, as when recorded.
    self
      .take_replayed_restores()
      .map_err(|error| format!("its replayed load failed: {error}"))?;
    self.end_replay();

    // Covers the tick from its commands to its observer, without the sleep.
    xrf_profiler::scope!("loop tick");

    // Written only into the tick's times, which the state never reads.
    let started: Instant = Instant::now();

    self.times.lateness = started.saturating_duration_since(due);

    if !self.gather() {
      return Ok(());
    }

    self.step()?;

    // Moving the clock keeps the frame's due time at the moment it is drawn, and the clock runs on from there after
    // the replay.
    if is_fast {
      self.restart_clock();
    }

    self.publish()?;
    self.observe();
    self.end_times(started);

    Ok(())
  }

  /// Collects the commands the next tick takes. Returns `false` when the replay must first be supplied one, whose name
  /// it then publishes.
  ///
  /// A live session takes what arrived. A replay takes the log's commands, without replies, and drops live ones, so
  /// their receivers get no answer. After a supply, the next call continues behind the supplied command.
  fn gather(&mut self) -> bool {
    let tick: u64 = self.get_tick();
    let Some(replay) = &mut self.replay else {
      for sent in self.sent.try_iter().chain(self.past_holds.drain(..)) {
        self.commands.push(sent);
      }

      return true;
    };

    self.sent.try_iter().for_each(drop);

    for command in replay.take_at(tick) {
      self.commands.push(LoopSentCommand { command, reply: None });
    }

    let Some(awaited) = replay.take_awaited(tick) else {
      return true;
    };

    log::info!("Game loop waits at tick {tick} for '{awaited}', which its replay takes there");
    self.is_awaiting = true;
    self.outlets.snapshots.set_awaited(Some(awaited));
    self.outlets.wake();

    false
  }

  /// Steps the state with the gathered commands, answers them, queues the step's events and runs the round trip.
  ///
  /// # Errors
  ///
  /// Returns why the step or the round trip failed.
  fn step(&mut self) -> Result<(), String> {
    let from: u64 = self.get_tick();

    if let Some(observer) = &mut self.observer {
      observer.on_commands(from, &self.commands.commands);
    }

    let LoopTickCommands { commands, outcomes, .. } = &mut self.commands;
    let stepping: Instant = Instant::now();
    let spans: LoopSpans<'_> = LoopSpans::timed(&mut self.times.spans);
    let stepped: XrfResult<Vec<S::Event>> = self
      .stepper
      .step_answered(commands.drain(..), spans, |outcome| outcomes.push(outcome));

    self.times.step = stepping.elapsed();
    self.commands.answer(from);

    let events: Vec<S::Event> = stepped.map_err(|error| error.to_string())?;

    self.outlets.events.push(from, self.stepper.get_restores(), events);

    // Runs before the frame and the observer, so both see the returned state.
    if let Some(round_trip) = &mut self.round_trip {
      self
        .stepper
        .round_trip(round_trip.as_mut())
        .map_err(|error| format!("its round trip failed: {error}"))?;
    }

    Ok(())
  }

  /// Publishes the stepped tick's frame, models and pace, then wakes the reader.
  ///
  /// # Errors
  ///
  /// Returns that the first tick did not begin the state.
  fn publish(&mut self) -> Result<(), String> {
    let tick: u64 = self.get_tick();

    // No frame may show an unfinished state; the waiting `start` returns when the thread ends.
    if self.begun.is_some() && !self.stepper.get_state().has_begun() {
      return Err(String::from("the state did not begin at its first step"));
    }

    let framing: Instant = Instant::now();
    let frame: LoopFrame<S::Frame> = self.stepper.get_frame();

    self.times.frame = framing.elapsed();
    self.outlets.snapshots.publish(self.clock.get_instant(tick), frame);

    let modelling: Instant = Instant::now();

    self.refresh_models();
    self.times.models = modelling.elapsed();

    let begun: Option<Sender<()>> = self.begun.take();

    if begun.is_some() {
      log::info!("Game loop's state began at tick {tick}");
    }

    if let Some(LoopStep { reason, .. }) = self.step.take_if(|step| tick >= step.until) {
      self.holds.hold(reason);
      log::info!("Game loop paused at tick {tick} by {reason}, its step done");
    }

    // The pace changes only at a tick after which the loop stands still, and after its frame is published.
    if self.is_held() {
      self.publish_pace();
    }

    // Releases the waiting `start`, which reads the pace set above.
    drop(begun);

    xrf_profiler::scope!("loop wake");

    self.outlets.wake();

    Ok(())
  }

  /// Tells the observer the stepped tick, and ends the replay with its last one.
  fn observe(&mut self) {
    if let Some(observer) = &mut self.observer {
      xrf_profiler::scope!("loop observer");
      observer.on_step(&self.stepper);
    }

    self.end_replay();
  }

  /// Ends the replay once its last part is over and notifies the observer. The next tick takes live commands.
  pub(super) fn end_replay(&mut self) {
    let tick: u64 = self.get_tick();

    if self.replay.take_if(|replay| replay.is_ended(tick)).is_none() {
      return;
    }

    log::info!("Game loop replayed its recorded session to tick {tick} and takes live commands from here");

    if let Some(observer) = &mut self.observer {
      observer.on_replay_end(&self.stepper);
    }

    self.replayed.store(tick, Ordering::Release);
  }

  /// Publishes the times of the tick begun at `started`, and gives up the time a thread too far behind has lost.
  fn end_times(&mut self, started: Instant) {
    let now: Instant = Instant::now();

    self.times.tick = now.saturating_duration_since(started);
    self.window.record(&self.times);
    self.outlets.snapshots.set_timings(self.window.get_timings());

    let behind: u64 = self.clock.get_tick_at(now).saturating_sub(self.get_tick());

    if behind > Self::MOST_BEHIND {
      log::warn!("Game loop fell {behind} ticks behind its clock, which gives that time up");
      self.restart_clock();
    }
  }
}
