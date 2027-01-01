#![doc = include_str!("../README.md")]

pub(crate) mod capture;
pub(crate) mod thread;
pub(crate) mod view;
pub(crate) mod viewport;
pub(crate) mod window;

#[cfg(test)]
mod tests;

pub use crate::capture::capture_event::CaptureEvent;
pub use crate::capture::capture_shot::CaptureShot;
pub use crate::capture::map::map_assembly::MapAssembly;
pub use crate::capture::map::map_tile::MapTile;
pub use crate::capture::object::object_picture::ObjectPicture;
pub use crate::capture::object::object_shot::ObjectShot;
pub use crate::capture::record::record_event::RecordEvent;
pub use crate::capture::record::record_frame::RecordFrame;
pub use crate::capture::sequence::sequence_event::SequenceEvent;
pub use crate::capture::sequence::sequence_gbuffer_flags::SequenceGBufferFlags;
pub use crate::capture::sequence::sequence_job::SequenceJob;
pub use crate::thread::queue::render_command::RenderCommand;
pub use crate::thread::queue::render_queue::RenderQueue;
pub use crate::thread::queue::render_wait::RenderWait;
pub use xrf_renderer_features::EmbeddedShaders;
pub use xrf_renderer_scene::probe_render_backend;
pub use xrf_renderer_scene::probe_render_backends;
