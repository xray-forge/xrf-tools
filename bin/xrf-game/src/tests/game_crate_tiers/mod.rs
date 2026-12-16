//! The tiers of the game's crates, read from their manifests: each crate declares its tier in its own
//! `[package.metadata.xrf]`, and a crate names only the tiers its tier's row allows, by normal, dev and build edges
//! alike. The crates are the packages `cargo metadata` finds below this crate's directory, this one included; one with
//! no tier or an unknown one fails, so a new crate cannot go unchecked.
//!
//! The simulation's tiers build with no window: walked over normal dependencies alone, through every workspace
//! package, the closure of their crates reaches no crate of a windowed family. `cargo metadata --no-deps` lists only
//! the workspace's packages, so a third-party crate is seen only where a workspace package declares it: one pulled in
//! by another third-party crate alone is not seen.
//!
//! Two families of crates from outside the tiers are named, by any edge, only by the tiers their row allows: the
//! transport (`xrf-game-wire`) by tools and the root, so the game keeps its own facts and they map them to the wire's
//! values; the crates that open a tree, its configs or a level by the server and the tiers above it, so the game below
//! takes what it needs already read.

mod families;
mod fixtures;
mod headless;
mod metadata;
mod tiers;
