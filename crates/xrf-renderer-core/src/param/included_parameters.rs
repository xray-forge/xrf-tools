use crate::graph::{GraphBuffer, GraphBufferAccess, GraphTexture, GraphTextureAccess};
use crate::param::pass_binding::PassBinding;
use crate::param::pass_resources::PassResources;
use crate::shader::ShaderDeclarations;

/// Bindings that several passes bind together, declared once with `#[derive(IncludedParameters)]` and taken in as one
/// `#[include]` field.
///
/// The bindings are numbered on from the field's first index. WGSL names each by joining the field's name and its own
/// (`sun_maps_cascades`), so a struct can be included twice under two names.
pub trait IncludedParameters {
  /// Number of bindings it takes.
  const COUNT: u32;

  /// Adds the layout entries, numbered from `first`.
  fn add_layout_entries(first: u32, entries: &mut Vec<wgpu::BindGroupLayoutEntry>);

  /// Adds `@group(G) @binding(i) var …;` for each binding, numbered from `first` and prefixed with `field`.
  fn add_wgsl_bindings(group: u32, first: u32, field: &str, lines: &mut Vec<String>);

  /// Adds the structs held by the uniforms and storage buffers.
  fn declare(declarations: &mut ShaderDeclarations);

  fn add_texture_accesses(&self, accesses: &mut Vec<(GraphTexture, GraphTextureAccess)>);

  fn add_buffer_accesses(&self, accesses: &mut Vec<(GraphBuffer, GraphBufferAccess)>);

  /// Adds each binding's resources for this frame, in field order.
  fn add_bindings<'r>(&'r self, resources: &dyn PassResources<'r>, bindings: &mut Vec<PassBinding<'r>>);

  /// Adds the uniforms' dynamic offsets, in binding order.
  fn add_dynamic_offsets(&self, offsets: &mut Vec<u32>);
}
