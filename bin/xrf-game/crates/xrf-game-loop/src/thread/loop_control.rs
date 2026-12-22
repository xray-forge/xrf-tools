use std::sync::mpsc::Sender;

use xrf_error::XrfError;

use crate::loop_stepper::LoopStepper;
use crate::state::loop_state::LoopState;
use crate::thread::loop_loaded::LoopLoaded;
use crate::thread::loop_pace_taken::LoopPaceTaken;
use crate::thread::loop_pause_reason::LoopPauseReason;
use crate::thread::loop_sent_command::LoopSentCommand;
use crate::thread::loop_step_taken::LoopStepTaken;

/// Snapshot reader, reading the state between ticks and replying on its own channel.
pub(crate) type LoopRead<S> = Box<dyn FnOnce(&LoopStepper<S>) + Send>;

/// Subscription's refresh, run on the loop thread after each published frame, each load and once on arrival: it
/// builds and publishes its model when what the model is built from changed, and answers `false`, reading nothing, once
/// its handle is gone, so the loop drops it.
pub(crate) type LoopModelRefresh<S> = Box<dyn FnMut(&LoopStepper<S>) -> bool + Send>;

/// Load replacing the state between ticks, as a saved game is put in place: given the stepper, or why the loop refused
/// the load, it returns whether the state was replaced and the answer the loop sends on its own channel once it took
/// over.
pub(crate) type LoopLoad<S> = Box<dyn FnOnce(Result<&mut LoopStepper<S>, XrfError>) -> LoopLoaded + Send>;

/// Request to the loop itself rather than its state, taken between ticks, paused or not. Each pace change replies with
/// the new pace, published first.
pub(crate) enum LoopControl<S: LoopState> {
  /// Holds the loop for the reason until released, ending a step the same reason asked; commands wait.
  Pause {
    reason: LoopPauseReason,
    reply: Sender<LoopPaceTaken>,
  },
  /// Releases the reason's hold and step; with no holds left, ticks resume from now, dropping the held time.
  Resume {
    reason: LoopPauseReason,
    reply: Sender<LoopPaceTaken>,
  },
  /// Ticks this many times at the loop's rate under all holds, then holds for the reason.
  Step {
    reason: LoopPauseReason,
    ticks: u64,
    reply: Sender<LoopStepTaken>,
  },
  /// Reads the state between ticks.
  Snapshot(LoopRead<S>),
  /// Keeps a model of the state fresh until its handle drops, answering once at once.
  Subscribe(LoopModelRefresh<S>),
  /// Replaces the state between ticks and moves the loop to `tick`, the tick it was saved at.
  Restore { tick: u64, load: LoopLoad<S> },
  /// Hands the next tick a command, which ticks whatever holds the loop.
  SendPastHolds(LoopSentCommand<S>),
  /// Hands the replay the command it waits for.
  Supply(LoopSentCommand<S>),
}
