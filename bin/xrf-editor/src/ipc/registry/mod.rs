//! Command surface of all plugin crates, joined for the application.
//!
//! Each crate pairs its wire names with Rust command paths in its `ipc/domains.rs`. It expands that list into its
//! plugin builders, dispatch handlers, Specta collections, routes and job kinds, as `xrf_editor_core::ipc` describes.
//!
//! `build.rs` expands every crate's list into inline plugin and ACL declarations, and `transport_routes` joins their
//! transport routes.

#[cfg(test)]
mod tests;
mod transport_routes;

pub(crate) use transport_routes::transport_routes;
