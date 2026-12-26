use std::sync::mpsc::Sender;

use xrf_error::XrfError;

use crate::loop_stepper::LoopStepper;
use crate::state::loop_state::LoopState;
use crate::thread::loop_loaded::LoopLoaded;
use crate::thread::loop_pace_taken::LoopPaceTaken;
use crate::thread::loop_pause_reason::LoopPauseReason;
use crate::thread::loop_sent_command::LoopSentCommand;
use crate::thread::loop_step_taken::LoopStepTaken;

/// Snapshot read of the state, replying on a channel it holds.
pub(crate) type LoopRead<S> = Box<dyn FnOnce(&LoopStepper<S>) + Send>;

/// Refresh of a subscription, run on arrival, after each published frame and after each load.
///
/// It publishes a new model when the inputs changed. It returns `false` without reading once the handle is dropped, and
/// the loop then discards it.
pub(crate) type LoopModelRefresh<S> = Box<dyn FnMut(&LoopStepper<S>) -> bool + Send>;

/// Load replacing the state between ticks.
///
/// It receives the stepper, or the reason the loop refuses the load, and returns whether the state was replaced with
/// the reply the loop sends once the load is complete.
pub(crate) type LoopLoad<S> = Box<dyn FnOnce(Result<&mut LoopStepper<S>, XrfError>) -> LoopLoaded + Send>;

/// Request to the loop itself rather than its state, taken between ticks, held or not.
pub(crate) enum LoopControl<S: LoopState> {
  /// Holds the loop for the reason until released, ending a step of the same reason.
  Pause {
    reason: LoopPauseReason,
    reply: Sender<LoopPaceTaken>,
  },
  /// Releases the reason's hold and step; with no holds left, ticks resume and the held time is dropped.
  Resume {
    reason: LoopPauseReason,
    reply: Sender<LoopPaceTaken>,
  },
  /// Runs this many ticks at the loop's rate despite all holds, then holds for the reason.
  Step {
    reason: LoopPauseReason,
    ticks: u64,
    reply: Sender<LoopStepTaken>,
  },
  /// Reads the state between ticks.
  Snapshot(LoopRead<S>),
  /// Keeps a model fresh until its handle drops.
  Subscribe(LoopModelRefresh<S>),
  /// Replaces the state between ticks and moves the loop to `tick`, the tick it was saved at.
  Restore { tick: u64, load: LoopLoad<S> },
  /// Passes the next tick a command, which ticks once even when the loop is held.
  SendPastHolds(LoopSentCommand<S>),
  /// Passes the replay the command it waits for.
  Supply(LoopSentCommand<S>),
}
