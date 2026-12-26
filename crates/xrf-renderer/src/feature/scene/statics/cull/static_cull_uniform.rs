use xrf_math::glam::{UVec4, Vec4};
use xrf_renderer_core::ShaderStruct;

/// Parameters of the cull beside the camera: the counts to test and the level of detail's thresholds.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "CullParams")]
pub(crate) struct StaticCullUniform {
  pub cluster_count: u32,
  pub row_count: u32,
  pub batch_count: u32,
  pub impostor_count: u32,
  /// Screen areas above which a progressive mesh is drawn whole and below which at its coarsest.
  pub glod_start: f32,
  pub glod_end: f32,
  /// Screen area at or below which an instanced place is dropped.
  pub discard_below: f32,
  /// Most clusters the early phase can set aside for the late one.
  pub candidate_capacity: u32,
  /// Whether clusters hidden by the depth are culled.
  pub is_occluding: u32,
  /// Screen areas below which an impostor is drawn and above which its trees are.
  pub lod_a: f32,
  pub lod_b: f32,
  /// Whether impostors replace distant trees.
  pub is_impostors: u32,
  /// Pads `lod_origin` to its offset, as a vector since a uniform's arrays step 16 bytes.
  pub pad: UVec4,
  /// Camera position that every view measures levels of detail from, shadow views too. `w` is 0 for an orthographic
  /// view, which draws everything at its finest.
  pub lod_origin: Vec4,
  /// Inward planes of the camera's frustum, widened for a turn, that a sun cascade keeping only received trees tests
  /// their shadows against. All 0 keeps everything.
  pub receivers: [Vec4; 6],
}
