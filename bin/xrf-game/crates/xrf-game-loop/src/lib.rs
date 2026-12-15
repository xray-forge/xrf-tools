#![doc = include_str!("../README.md")]

pub(crate) mod clock;
pub(crate) mod loop_stepper;
pub(crate) mod model;
pub(crate) mod record;
pub(crate) mod snapshot;
pub(crate) mod state;
pub(crate) mod thread;
pub(crate) mod timing;

#[cfg(test)]
mod tests;

pub use crate::clock::loop_clock::LoopClock;
pub use crate::clock::loop_time::LoopTime;
pub use crate::loop_stepper::LoopStepper;
pub use crate::model::loop_model::LoopModel;
pub use crate::model::loop_model_read::LoopModelRead;
pub use crate::model::loop_subscription::LoopSubscription;
pub use crate::record::loop_command_log::LoopCommandLog;
pub use crate::record::loop_logged_command::LoopLoggedCommand;
pub use crate::record::loop_logged_restore::{LoopLoggedLoad, LoopLoggedRestore};
pub use crate::record::loop_observer::LoopObserver;
pub use crate::record::loop_replay::LoopReplay;
pub use crate::record::loop_round_trip::LoopRoundTrip;
pub use crate::record::loop_session::LoopSession;
pub use crate::snapshot::loop_event::LoopEvent;
pub use crate::snapshot::loop_events::LoopEvents;
pub use crate::snapshot::loop_frame::LoopFrame;
pub use crate::snapshot::loop_pace::LoopPace;
pub use crate::snapshot::loop_read::LoopRead;
pub use crate::snapshot::loop_snapshots::LoopSnapshots;
pub use crate::snapshot::loop_status::LoopStatus;
pub use crate::state::loop_blend::LoopBlend;
pub use crate::state::loop_outcome::LoopOutcome;
pub use crate::state::loop_state::LoopState;
pub use crate::state::loop_system::LoopSystem;
pub use crate::thread::game_loop::GameLoop;
pub use crate::thread::loop_answer::LoopAnswer;
pub use crate::thread::loop_error::LoopError;
pub use crate::thread::loop_pace_taken::LoopPaceTaken;
pub use crate::thread::loop_pause_reason::LoopPauseReason;
pub use crate::thread::loop_step_taken::LoopStepTaken;
pub use crate::timing::loop_span::LoopSpan;
pub use crate::timing::loop_span_timed::LoopSpanTimed;
pub use crate::timing::loop_spans::LoopSpans;
pub use crate::timing::loop_timing::LoopTiming;
pub use crate::timing::loop_timing_sums::LoopTimingSums;
pub use crate::timing::loop_timings::LoopTimings;
