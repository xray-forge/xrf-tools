//! A run: the handle an operation is given, the scopes it enters, how it is cancelled and when it reports.

mod job_handle;
mod job_outcome;
mod job_scope;
mod job_state;
mod progress_throttle;
mod scope_state;

pub use job_handle::JobHandle;
pub use job_outcome::JobOutcome;
pub use job_scope::JobScope;
pub(crate) use job_state::JobState;
pub(crate) use progress_throttle::ProgressThrottle;
pub(crate) use scope_state::ScopeState;
