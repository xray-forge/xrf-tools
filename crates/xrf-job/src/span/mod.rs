//! Named, timed parts of a job's work, also marked for the profiler.

mod job_span;
mod recorded_span;
mod span_record;

pub use job_span::JobSpan;
pub(crate) use recorded_span::RecordedSpan;
pub(crate) use span_record::SpanRecord;
