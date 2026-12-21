//! The named stretches of a job's work, timed by the job's clock and marked for a profiler while they run.

mod job_span;
mod recorded_span;
mod span_record;

pub use job_span::JobSpan;
pub(crate) use recorded_span::RecordedSpan;
pub(crate) use span_record::SpanRecord;
