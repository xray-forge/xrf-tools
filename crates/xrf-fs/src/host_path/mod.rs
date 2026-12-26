//! Safe host paths for names taken from data, and helpers that display and resolve host paths.

mod host_destination;
mod host_file_identity;
mod host_file_link;
mod host_file_name;
mod host_link_policy;
mod host_name_fault;
mod host_path_forms;
mod host_relative_path;

#[cfg(test)]
mod tests;

pub use host_destination::HostDestination;
pub use host_file_identity::HostFileIdentity;
pub use host_file_link::resolve_file_link;
pub use host_file_name::HostFileName;
pub use host_link_policy::HostLinkPolicy;
pub(crate) use host_name_fault::HostNameFault;
pub use host_path_forms::{format_path, format_path_or, format_portable_path, resolve_absolute_path};
pub use host_relative_path::HostRelativePath;
