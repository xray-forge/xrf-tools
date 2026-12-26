//! Reading one texture: its address, its two files, its description, and the SDK's names for descriptor values.

pub(crate) mod commands;
mod description;
pub(crate) mod routes;
mod vocabulary;

pub(crate) use description::{TextureDescription, TextureFiles, TextureSource};
pub(crate) use vocabulary::TextureVocabulary;
