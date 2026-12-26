//! Description of the running application and its current cost.
//!
//! Readings are separate commands by lifetime, so a poll repeats only the changing ones. The build is fixed at compile
//! time, the host is fixed while the application runs, and usage is valid only at the moment it is read.

pub(crate) mod commands;
pub(crate) mod memory;
mod probe;
mod report;
mod startup;

pub use probe::MachineProbeState;
pub(crate) use report::{HostInfo, RuntimeSnapshot};
pub use startup::StartupLog;
