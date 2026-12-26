//! Workspace packages from `cargo metadata`, and the game's crates among them.

pub(super) mod cargo_dependency;
pub(super) mod cargo_metadata;
pub(super) mod cargo_package;
mod game_crate_members;
