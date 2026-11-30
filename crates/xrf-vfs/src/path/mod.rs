//! X-Ray logical paths: the engine identities every mount, scope and lookup is keyed by.

mod xray_collision_site;
mod xray_data_root;
mod xray_logical_path;
mod xray_path_collision;

pub use xray_collision_site::XrayCollisionSite;
pub(crate) use xray_data_root::XrayDataRoot;
pub use xray_logical_path::XrayLogicalPath;
pub(crate) use xray_logical_path::{
  is_component_prefix, join, normalize, normalize_base, normalize_host_relative, resolve_host_relative,
};
pub use xray_path_collision::XrayPathCollision;
