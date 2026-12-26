//! Mounts in search order, and the plans that turn host paths into them.

pub(crate) mod fsgame;
mod plan;
mod root;
#[cfg(test)]
mod tests;
mod xray_mount;
mod xray_mount_id;
mod xray_mount_mode;

pub use fsgame::{FsgameDeclaration, FsgameFile, XraySdkInstallation};
pub use plan::XraySkippedMount;
pub(crate) use plan::{XrayMountPlan, XrayOpenedSources, XrayPlannedMount};
pub use root::{XrayRoot, XrayRootKind, XrayRootProbe, XrayRoots};
pub use xray_mount::XrayMount;
pub use xray_mount_id::XrayMountId;
pub use xray_mount_mode::XrayMountMode;
