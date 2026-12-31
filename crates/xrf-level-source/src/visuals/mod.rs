//! Visuals of spawned objects, packed, posed and dressed, with their session cache and reader.

pub(crate) mod authored_file;
pub(crate) mod authored_model;
pub(crate) mod placeholder_visual;
mod spawn_visual;
pub(crate) mod spawn_visual_key;
mod spawn_visual_reader;
mod spawn_visuals;
pub(crate) mod visual_file;

pub use spawn_visual::SpawnVisual;
pub use spawn_visual_reader::SpawnVisualReader;
pub use spawn_visuals::SpawnVisuals;
