//! Thread placement on the machine's processors, and thread priority.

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
