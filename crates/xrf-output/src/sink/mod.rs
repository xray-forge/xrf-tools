//! Message sinks: the [`Output`] trait, and sinks that record or discard messages.

pub(crate) mod noop_output;
pub(crate) mod output;
pub(crate) mod recording_output;

pub use crate::sink::noop_output::NoopOutput;
pub use crate::sink::output::Output;
pub use crate::sink::recording_output::RecordingOutput;
