//! The VFS snapshot: ordered mounts searched first-hit-wins, the revisions of what they hold, what it retains after
//! parsing and what it read; and the host owning the current one.

pub(crate) mod cache;
mod planned_opening;
#[cfg(test)]
pub(crate) mod tests;
pub(crate) mod trace;
mod xray_host_opening;
mod xray_vfs;
mod xray_vfs_host;

pub use cache::{XrayCachePolicy, XrayCacheStats};
pub(crate) use planned_opening::PlannedOpening;
pub use trace::{XrayReadTrace, XrayReadTraceEntry, XrayReadTraceHotPath, XrayReadTraceSummary};
pub(crate) use xray_host_opening::XrayHostOpening;
pub use xray_vfs::XrayVfs;
pub use xray_vfs_host::XrayVfsHost;
