//! X-Ray logical paths, the engine identities that mounts, scopes and lookups use as keys.

mod xray_collision_site;
mod xray_logical_path;
mod xray_path_collision;

pub use xray_collision_site::XrayCollisionSite;
pub use xray_logical_path::XrayLogicalPath;
pub(crate) use xray_logical_path::{
  is_component_prefix, join, normalize, normalize_base, normalize_host_relative, resolve_host_relative,
};
pub use xray_path_collision::XrayPathCollision;
