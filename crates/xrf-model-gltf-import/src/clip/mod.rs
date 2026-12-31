//! Clips of a file, and their keys in the space of the game's bones.

pub(crate) mod bone_space;
pub(crate) mod clip_frames;
pub(crate) mod gltf_clip_import;
pub(crate) mod gltf_clips;
pub(crate) mod gltf_tracks;
pub(crate) mod key_curve;
pub(crate) mod key_times;

pub use gltf_clip_import::GltfClipImport;
