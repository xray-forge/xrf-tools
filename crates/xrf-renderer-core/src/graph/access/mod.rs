//! Declared uses of a pass's resources: accesses and attachments.

mod graph_buffer_access;
mod graph_color_attachment;
mod graph_depth_attachment;
mod graph_target;
mod graph_texture_access;

pub use graph_buffer_access::GraphBufferAccess;
pub use graph_color_attachment::GraphColorAttachment;
pub use graph_depth_attachment::GraphDepthAttachment;
pub(crate) use graph_target::GraphTarget;
pub use graph_texture_access::GraphTextureAccess;
