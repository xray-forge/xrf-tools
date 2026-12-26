use crate::graph::{GraphBuffer, GraphBufferAccess, GraphTexture, GraphTextureAccess};
use crate::param::pass_binding::PassBinding;
use crate::param::pass_resources::PassResources;
use crate::shader::ShaderDeclarations;

/// One bind group of a pass, declared as a struct with `#[derive(PassParameters)]`.
///
/// The struct gives the group's layout, the WGSL declaring its bindings, the graph accesses it makes and the resources
/// it binds.
pub trait PassParameters {
  /// Bind group index, in the WGSL declarations and when binding.
  const GROUP: u32;
  /// Key of the layout in the bind group cache: the struct's path.
  const LAYOUT_KEY: &'static str;

  /// Returns the layout entries, in field order.
  fn get_layout_entries() -> Vec<wgpu::BindGroupLayoutEntry>;

  /// Returns each binding's index, in field order.
  fn list_binding_indices() -> Vec<u32> {
    Self::get_layout_entries().iter().map(|entry| entry.binding).collect()
  }

  /// Returns the WGSL extensions its bindings need: `wgpu_binding_array` for a binding array, `wgpu_ray_query` for an
  /// acceleration structure.
  fn list_enables() -> Vec<&'static str> {
    let entries: Vec<wgpu::BindGroupLayoutEntry> = Self::get_layout_entries();

    [
      entries
        .iter()
        .any(|entry| entry.count.is_some())
        .then_some("wgpu_binding_array"),
      entries
        .iter()
        .any(|entry| matches!(entry.ty, wgpu::BindingType::AccelerationStructure { .. }))
        .then_some("wgpu_ray_query"),
    ]
    .into_iter()
    .flatten()
    .collect()
  }

  /// Creates the layout outside any cache.
  ///
  /// Layouts with the same entries are interchangeable, so a pipeline made with this one accepts bind groups from any
  /// `BindGroupCache`.
  fn create_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some(Self::LAYOUT_KEY),
      entries: &Self::get_layout_entries(),
    })
  }

  /// Returns `@group(G) @binding(i) var …;` for each binding, in field order.
  ///
  /// A binding takes its field's name; one from an included struct joins the field's name and its own.
  fn list_wgsl_bindings() -> Vec<String>;

  /// Returns the WGSL bindings, one per line.
  fn get_wgsl_bindings() -> String {
    Self::list_wgsl_bindings().into_iter().map(|line| line + "\n").collect()
  }

  /// Adds the structs held by the uniforms and storage buffers.
  fn declare(declarations: &mut ShaderDeclarations);

  fn list_texture_accesses(&self) -> Vec<(GraphTexture, GraphTextureAccess)>;

  fn list_buffer_accesses(&self) -> Vec<(GraphBuffer, GraphBufferAccess)>;

  /// Returns each binding's resources for this frame, in field order.
  fn list_bindings<'r>(&'r self, resources: &dyn PassResources<'r>) -> Vec<PassBinding<'r>>;

  /// Returns the uniforms' dynamic offsets, in binding order as wgpu reads them.
  fn list_dynamic_offsets(&self) -> Vec<u32>;
}
