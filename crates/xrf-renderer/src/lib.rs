#![doc = include_str!("../README.md")]

pub(crate) mod asset;
pub(crate) mod capture;
pub(crate) mod context;
pub(crate) mod feature;
pub(crate) mod frame;
pub(crate) mod lighting;
pub(crate) mod pass;
pub(crate) mod scene;
pub(crate) mod shader;
pub(crate) mod thread;
pub(crate) mod view;
pub(crate) mod viewport;
pub(crate) mod window;

#[cfg(test)]
mod tests;

pub use crate::capture::capture_event::CaptureEvent;
pub use crate::capture::capture_shot::CaptureShot;
pub use crate::capture::cube::cube_assembly::CubeAssembly;
pub use crate::capture::cube::cube_face::CubeFace;
pub use crate::capture::map::map_assembly::MapAssembly;
pub use crate::capture::map::map_tile::MapTile;
pub use crate::capture::object::object_picture::ObjectPicture;
pub use crate::capture::object::object_shot::ObjectShot;
pub use crate::capture::record::record_event::RecordEvent;
pub use crate::capture::record::record_frame::RecordFrame;
pub use crate::capture::sequence::sequence_event::SequenceEvent;
pub use crate::capture::sequence::sequence_gbuffer_flags::SequenceGBufferFlags;
pub use crate::capture::sequence::sequence_job::SequenceJob;
pub use crate::context::backend_probe::{probe_render_backend, probe_render_backends};
pub use crate::shader::embedded_shaders::EmbeddedShaders;
pub use crate::thread::queue::render_command::RenderCommand;
pub use crate::thread::queue::render_queue::RenderQueue;
pub use crate::thread::queue::render_wait::RenderWait;
