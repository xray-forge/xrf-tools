use xrf_math::glam::Vec4;
use xrf_renderer_derive::{IncludedParameters, PassParameters, ShaderStruct};

use crate::graph::{GraphBuffer, GraphBufferAccess, GraphTexture, GraphTextureAccess};
use crate::param::{
  AccelerationStructureBinding, PassBinding, PassBindingLayout, PassParameters, PassResources, StorageArray,
  StorageArrayMut, StorageValue, StorageValueMut, UniformBinding,
};
use crate::shader::{ShaderAtomicU32, ShaderDeclarations};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
pub(super) struct Settings {
  pub factor: Vec4,
}

/// A ring uniform, an array read and an array written.
#[derive(PassParameters)]
#[parameters(group = 0)]
pub(super) struct Scale {
  #[uniform]
  pub settings: UniformBinding<Settings>,
  #[storage]
  pub input: StorageArray<u32>,
  #[storage]
  pub output: StorageArrayMut<u32>,
}

/// Atomic counters and a range of a list.
#[derive(PassParameters)]
#[parameters(group = 0)]
pub(super) struct Count {
  #[storage]
  pub counters: StorageArrayMut<ShaderAtomicU32>,
  #[storage]
  pub list: StorageArray<u32>,
}

/// Every texture and sampler kind a blur needs.
#[derive(PassParameters)]
#[parameters(group = 1)]
pub(super) struct Blur<'a> {
  #[texture(d2, float)]
  pub source: GraphTexture,
  #[texture(d2, depth)]
  pub depth: GraphTexture,
  #[storage_texture(d2, rgba16float, write)]
  pub destination: GraphTexture,
  #[sampler(filtering)]
  pub linear: &'a wgpu::Sampler,
}

/// A value read from a buffer's start, and one read and written.
#[derive(PassParameters)]
#[parameters(group = 0)]
pub(super) struct Head {
  #[storage]
  pub settings: StorageValue<Settings>,
  #[storage]
  pub state: StorageValueMut<Settings>,
}

/// A texture and a binding array of four.
#[derive(PassParameters)]
#[parameters(group = 3)]
pub(super) struct Environment {
  #[texture(cube, float)]
  pub sky: GraphTexture,
  #[texture(cube, float)]
  pub cubes: [GraphTexture; ENVIRONMENT_CUBES],
}

/// An acceleration structure and the records its hits read.
#[derive(PassParameters)]
#[parameters(group = 3)]
pub(super) struct Traced<'a> {
  #[acceleration_structure]
  pub scene: AccelerationStructureBinding<'a>,
  #[storage]
  pub records: StorageArray<u32>,
}

/// Number of cubes [`Environment`] binds.
pub(super) const ENVIRONMENT_CUBES: usize = 4;

/// Textures only, which need no device to build.
#[derive(PassParameters)]
#[parameters(group = 1)]
pub(super) struct Shade {
  #[texture(d2, float)]
  pub source: GraphTexture,
  #[texture(d2, depth)]
  pub depth: GraphTexture,
  #[storage_texture(d2, rgba16float, write)]
  pub destination: GraphTexture,
}

/// First of two passes sharing a module: a texture both declare alike, then its own binding after a gap.
#[derive(PassParameters)]
#[parameters(group = 2)]
pub(super) struct Surface {
  #[texture(d2, float)]
  pub scene: GraphTexture,
  #[binding(3)]
  #[texture(d2, float)]
  pub foam: GraphTexture,
  #[texture(d2, float)]
  pub waves: GraphTexture,
}

/// Second pass of the module: the shared texture, and its own binding in the gap [`Surface`] leaves.
#[derive(PassParameters)]
#[parameters(group = 2)]
pub(super) struct Reflection {
  #[texture(d2, float)]
  pub scene: GraphTexture,
  #[texture(d2, depth)]
  pub depth: GraphTexture,
}

/// Pass that declares the binding in [`Surface`]'s gap differently from [`Reflection`].
#[derive(PassParameters)]
#[parameters(group = 2)]
pub(super) struct Clashing {
  #[binding(1)]
  #[texture(d2, float)]
  pub history: GraphTexture,
}

/// Pass with a valid binding before one that clashes as in [`Clashing`].
#[derive(PassParameters)]
#[parameters(group = 2)]
pub(super) struct ClashingLate {
  #[binding(5)]
  #[texture(d2, float)]
  pub ripples: GraphTexture,
  #[binding(1)]
  #[texture(d2, float)]
  pub history: GraphTexture,
}

/// Two shadow maps and their filter settings, bound together by several passes.
#[derive(IncludedParameters)]
pub(super) struct Cascades {
  #[texture(d2_array, depth)]
  pub near: GraphTexture,
  #[texture(d2_array, depth)]
  pub far: GraphTexture,
  #[uniform]
  pub settings: UniformBinding<Settings>,
}

/// [`Cascades`] and a sampler: a struct that includes another.
#[derive(IncludedParameters)]
pub(super) struct Light<'a> {
  #[include]
  pub cascades: Cascades,
  #[sampler(comparison)]
  pub compare: &'a wgpu::Sampler,
}

/// Pass that includes a light between its own bindings.
#[derive(PassParameters)]
#[parameters(group = 1)]
pub(super) struct Lit<'a> {
  #[texture(d2, float)]
  pub albedo: GraphTexture,
  #[include]
  pub sun: Light<'a>,
  #[storage]
  pub output: StorageArrayMut<u32>,
}

/// Pass that includes [`Cascades`] after a binding numbered by hand, and again under a second name.
#[derive(PassParameters)]
#[parameters(group = 2)]
pub(super) struct Twice {
  #[binding(4)]
  #[texture(d2, float)]
  pub scene: GraphTexture,
  #[binding(1)]
  #[texture(d2, float)]
  pub history: GraphTexture,
  #[include]
  pub sun: Cascades,
  #[include]
  pub moon: Cascades,
}

/// Hand-written parameters that number two bindings and declare one of them.
pub(super) struct Undeclared;

impl PassParameters for Undeclared {
  const GROUP: u32 = 3;
  const LAYOUT_KEY: &'static str = "Undeclared";

  fn get_layout_entries() -> Vec<wgpu::BindGroupLayoutEntry> {
    let sample: wgpu::TextureSampleType = wgpu::TextureSampleType::Float { filterable: true };

    vec![
      PassBindingLayout::texture(0, sample, wgpu::TextureViewDimension::D2),
      PassBindingLayout::texture(1, sample, wgpu::TextureViewDimension::D2),
    ]
  }

  fn list_wgsl_bindings() -> Vec<String> {
    vec![String::from("@group(3) @binding(0) var scene: texture_2d<f32>;")]
  }

  fn declare(_: &mut ShaderDeclarations) {}

  fn list_texture_accesses(&self) -> Vec<(GraphTexture, GraphTextureAccess)> {
    Vec::new()
  }

  fn list_buffer_accesses(&self) -> Vec<(GraphBuffer, GraphBufferAccess)> {
    Vec::new()
  }

  fn list_bindings<'r>(&'r self, _: &dyn PassResources<'r>) -> Vec<PassBinding<'r>> {
    Vec::new()
  }

  fn list_dynamic_offsets(&self) -> Vec<u32> {
    Vec::new()
  }
}
