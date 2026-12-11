//! How the operating system schedules a thread: the processors it runs on, chosen from the machine's topology, and its
//! priority against every other ready thread.

mod cpu_sets;
mod cpu_topology;
mod logical_processor;
mod thread_priority;
#[cfg(windows)]
mod windows_cpu_sets;

pub use cpu_sets::CpuSets;
pub use cpu_topology::CpuTopology;
pub use logical_processor::LogicalProcessor;
pub use thread_priority::ThreadPriority;
