use crate::graph::{GraphBuffer, GraphBufferAccess, GraphTexture, GraphTextureAccess};
use crate::param::pass_binding::PassBinding;
use crate::param::pass_resources::PassResources;
use crate::shader::ShaderDeclarations;

/// One bind group of a pass, declared once as a struct (`#[derive(PassParameters)]`): its layout, the WGSL that
/// declares its bindings, the graph accesses it makes, and the resources it binds, a binding per field or a run of them
/// per included struct.
pub trait PassParameters {
  /// The bind group index its WGSL declarations name, and the one it is bound at.
  const GROUP: u32;
  /// What the bind group cache knows its layout by: the struct's path.
  const LAYOUT_KEY: &'static str;

  /// Its layout entries, in field order.
  fn get_layout_entries() -> Vec<wgpu::BindGroupLayoutEntry>;

  /// Each binding's index, in field order.
  fn list_binding_indices() -> Vec<u32> {
    Self::get_layout_entries().iter().map(|entry| entry.binding).collect()
  }

  /// The WGSL extensions its bindings need enabled: `wgpu_binding_array` for a binding array, `wgpu_ray_query` for an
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

  /// A layout of its entries. Layouts of the same entries are interchangeable, so a pipeline made with this one takes
  /// the bind groups any `BindGroupCache` makes for the struct.
  fn create_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some(Self::LAYOUT_KEY),
      entries: &Self::get_layout_entries(),
    })
  }

  /// `@group(G) @binding(i) var …;` for each binding, in field order: a field's named as the field is, an included
  /// struct's as the field and its own name joined.
  fn list_wgsl_bindings() -> Vec<String>;

  /// Its WGSL bindings, a line each.
  fn get_wgsl_bindings() -> String {
    Self::list_wgsl_bindings().into_iter().map(|line| line + "\n").collect()
  }

  /// Adds the structs its uniforms and storage arrays hold.
  fn declare(declarations: &mut ShaderDeclarations);

  fn list_texture_accesses(&self) -> Vec<(GraphTexture, GraphTextureAccess)>;

  fn list_buffer_accesses(&self) -> Vec<(GraphBuffer, GraphBufferAccess)>;

  /// What each binding binds this frame, in field order.
  fn list_bindings<'r>(&'r self, resources: &dyn PassResources<'r>) -> Vec<PassBinding<'r>>;

  /// The uniforms' offsets into their upload ring, in binding order, as wgpu reads them.
  fn list_dynamic_offsets(&self) -> Vec<u32>;
}
