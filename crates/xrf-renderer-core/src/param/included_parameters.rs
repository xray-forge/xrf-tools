use crate::graph::{GraphBuffer, GraphBufferAccess, GraphTexture, GraphTextureAccess};
use crate::param::pass_binding::PassBinding;
use crate::param::pass_resources::PassResources;
use crate::shader::ShaderDeclarations;

/// A run of bindings that a pass's parameters take in as one field (`#[include]`), declared once as a struct
/// (`#[derive(IncludedParameters)]`) for every pass binding the same resources together. Its bindings are numbered on
/// one after another from the field's first, and each is named in WGSL as the field and its own name joined
/// (`sun_maps_cascades`), so one struct may be taken in twice under two names.
pub trait IncludedParameters {
  /// How many bindings it takes.
  const COUNT: u32;

  /// Adds its layout entries, numbered on from `first`.
  fn add_layout_entries(first: u32, entries: &mut Vec<wgpu::BindGroupLayoutEntry>);

  /// Adds `@group(G) @binding(i) var …;` for each binding, numbered on from `first` and named under `field`.
  fn add_wgsl_bindings(group: u32, first: u32, field: &str, lines: &mut Vec<String>);

  /// Adds the structs its uniforms and storage arrays hold.
  fn declare(declarations: &mut ShaderDeclarations);

  fn add_texture_accesses(&self, accesses: &mut Vec<(GraphTexture, GraphTextureAccess)>);

  fn add_buffer_accesses(&self, accesses: &mut Vec<(GraphBuffer, GraphBufferAccess)>);

  /// Adds what each binding binds this frame, in field order.
  fn add_bindings<'r>(&'r self, resources: &dyn PassResources<'r>, bindings: &mut Vec<PassBinding<'r>>);

  /// Adds the uniforms' offsets into their upload ring, in binding order.
  fn add_dynamic_offsets(&self, offsets: &mut Vec<u32>);
}
