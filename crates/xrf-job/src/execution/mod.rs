//! How wide a run may go: the request a caller makes, the plan it resolves to, and a lock safe to wait on in a pool;
//! and how the operating system ranks a thread.

mod execution_origin;
mod execution_plan;
mod execution_request;
mod host_processors;
mod pool_once_lock;
mod thread_priority;

pub use execution_origin::ExecutionOrigin;
pub use execution_plan::ExecutionPlan;
pub use execution_request::ExecutionRequest;
pub(crate) use host_processors::HostProcessors;
pub use pool_once_lock::PoolOnceLock;
pub use thread_priority::ThreadPriority;
