//! Executing a compiled graph: its resources resolved for the frame, its encode groups recorded, and the context each
//! pass records with.

mod compute_context;
mod encoder_context;
mod executed_graph;
mod executed_group;
mod graph_bindings;
mod graph_pass_scope;
mod graph_resolved_texture;
mod graph_resources;
mod graph_runtime;
mod group_recorder;
mod pass_marker;
mod raster_context;
mod recorded_group;

pub use compute_context::ComputeContext;
pub use encoder_context::EncoderContext;
pub use executed_graph::ExecutedGraph;
pub use executed_group::ExecutedGroup;
pub use graph_bindings::GraphBindings;
pub use graph_resolved_texture::GraphResolvedTexture;
pub(crate) use graph_resources::GraphResources;
pub use graph_runtime::GraphRuntime;
pub(crate) use group_recorder::GroupRecorder;
pub use pass_marker::PassMarker;
pub use raster_context::RasterContext;
pub(crate) use recorded_group::RecordedGroup;
