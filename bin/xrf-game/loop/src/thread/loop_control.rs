use std::sync::mpsc::Sender;

use crate::loop_stepper::LoopStepper;
use crate::thread::loop_pace_taken::LoopPaceTaken;
use crate::thread::loop_pause_reason::LoopPauseReason;
use crate::thread::loop_step_taken::LoopStepTaken;

/// A snapshot's reader: it reads the state between two ticks and answers on its own channel.
pub(crate) type LoopRead<S> = Box<dyn FnOnce(&LoopStepper<S>) + Send>;

/// What the game asks of the loop itself rather than of its state, taken between two ticks, paused or not. Each change
/// of pace answers the pace it left, published before the answer is sent.
pub(crate) enum LoopControl<S> {
  /// Hold the loop for the reason until it is let go, a step asked for the same reason ending where it stands;
  /// commands wait meanwhile.
  Pause {
    reason: LoopPauseReason,
    reply: Sender<LoopPaceTaken>,
  },
  /// Let go the hold for the reason, and a step asked for it, ticking again from now once none stands, the time held
  /// given up.
  Resume {
    reason: LoopPauseReason,
    reply: Sender<LoopPaceTaken>,
  },
  /// Tick this many ticks at the loop's rate under every hold, then hold for the reason.
  Step {
    reason: LoopPauseReason,
    ticks: u64,
    reply: Sender<LoopStepTaken>,
  },
  /// Read the state as it stands between two ticks.
  Snapshot(LoopRead<S>),
}
