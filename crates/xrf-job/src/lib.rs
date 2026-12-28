#![doc = include_str!("../README.md")]

mod execution;
mod job;
pub mod parallel;
mod progress;
mod scheduling;
mod span;
#[cfg(any(test, feature = "testing"))]
pub mod testing;

#[cfg(test)]
mod tests;

pub use crate::execution::{ExecutionOrigin, ExecutionPlan, ExecutionRequest, PoolOnceLock, ReadAhead};
pub use crate::job::{JobHandle, JobOutcome, JobScope};
pub use crate::progress::{JobProgress, NoopSink, ProgressScope, ProgressSink, ProgressUnit, RecordingSink};
pub use crate::scheduling::{
  CpuSets, CpuTopology, LogicalProcessor, SystemThreadId, ThreadHeartbeat, ThreadPriority, ThreadPulse,
};
pub use crate::span::JobSpan;
