//! A run: the handle an operation is given, the levels it enters, how it is cancelled and when it reports.

mod job_handle;
mod job_outcome;
mod job_scope;
mod job_state;
mod level_state;
mod progress_throttle;

pub use job_handle::JobHandle;
pub use job_outcome::JobOutcome;
pub use job_scope::JobScope;
pub(crate) use job_state::JobState;
pub(crate) use level_state::LevelState;
pub(crate) use progress_throttle::ProgressThrottle;
