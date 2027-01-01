use std::sync::atomic::Ordering;

use xrf_error::{XrfError, XrfResult};

use crate::record::loop_logged_restore::LoopLoggedRestore;
use crate::state::loop_state::LoopState;
use crate::thread::loop_control::LoopLoad;
use crate::thread::loop_error::LoopError;
use crate::thread::loop_loaded::LoopLoaded;
use crate::thread::loop_sent_command::LoopSentCommand;
use crate::thread::loop_thread::LoopThread;

impl<S: LoopState> LoopThread<S> {
  /// Puts `load` in place at tick `to` and answers it. A replay refuses it.
  pub(super) fn restore(&mut self, to: u64, load: LoopLoad<S>) {
    let from: u64 = self.get_tick();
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
      self.finish_restore(from, to);
    }

    (loaded.answer)();
  }

  /// Puts in place each load the recording took at the current tick, as `restore` does a live one.
  ///
  /// # Errors
  ///
  /// Returns the load's error, after which the replay cannot follow its recording.
  pub(super) fn take_replayed_restores(&mut self) -> XrfResult<()> {
    loop {
      let from: u64 = self.get_tick();
      let Some(LoopLoggedRestore { tick: to, load }) =
        self.replay.as_mut().and_then(|replay| replay.take_restore(from))
      else {
        return Ok(());
      };

      self.stepper.restore(to, load)?;
      self.finish_restore(from, to);
    }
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

  /// Continues from a load that moved the loop from tick `from` to `to`.
  ///
  /// It ends a running step, restarts the clock at `to`, publishes the pace and frame, refreshes the subscribed models
  /// and notifies the observer.
  fn finish_restore(&mut self, from: u64, to: u64) {
    match self.step.take() {
      Some(step) => log::info!(
        "Game loop restored at tick {to}, from tick {from}, its step to tick {} stopped",
        step.until
      ),
      None => log::info!("Game loop restored at tick {to}, from tick {from}"),
    }

    // The next tick is due one step from now.
    self.restart_clock();
    self.publish_pace();
    self
      .outlets
      .snapshots
      .publish(self.clock.get_instant(to), self.stepper.get_frame());
    self.refresh_models();

    if let Some(observer) = &mut self.observer {
      observer.on_restore(from, &self.stepper);
    }
  }
}
