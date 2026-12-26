//! Compilation of a declared frame graph: culling, lifetimes, pooling, render pass merging and encode groups, and the
//! compiled graph it gives.

mod compiled_graph;
mod compiled_pass;
mod encode_group;
mod graph_compile_options;
mod graph_compiler;
mod transient_slot;

pub use compiled_graph::CompiledGraph;
pub(crate) use compiled_pass::CompiledPass;
pub use encode_group::EncodeGroup;
pub use graph_compile_options::GraphCompileOptions;
pub(crate) use graph_compiler::GraphCompiler;
pub use transient_slot::TransientSlot;
