//! What `cargo metadata` answers about the workspace's packages, and which of them are the game's crates.

pub(super) mod cargo_dependency;
pub(super) mod cargo_metadata;
pub(super) mod cargo_package;
mod game_crate_members;
