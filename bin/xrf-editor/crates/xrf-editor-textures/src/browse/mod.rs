//! Browsing a root set: its textures, listed by reference or by path, and the badges read from their descriptors.

mod catalog;
pub(crate) mod commands;
mod summary;

pub use catalog::TextureBrowses;
pub(crate) use catalog::{TextureCatalog, TextureCatalogMode, TextureEntry, TextureRole};
pub(crate) use summary::{TextureBadges, TextureBumpPair, TextureMaterialSummary};
