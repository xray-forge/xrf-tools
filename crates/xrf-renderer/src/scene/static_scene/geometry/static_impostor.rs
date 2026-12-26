use xrf_math::glam::Vec4;
use xrf_renderer_core::ShaderStruct;

/// Impostor of a clump of trees seen from eight sides, as `static/records.wgsl` declares it. Its corners are stored
/// apart, `CORNERS` an impostor, in impostor order.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Impostor")]
pub(crate) struct StaticImpostor {
  /// Bounding sphere of the clump in renderer space.
  pub sphere: Vec4,
  /// Normal of each facet, facing back along its viewing direction.
  pub normals: [Vec4; 8],
  /// `FLOD::lod_factor`, the scale of its sphere's screen area.
  pub factor: f32,
  /// Surface row.
  pub surface: u32,
  pub _pad: [u32; 2],
}

impl StaticImpostor {
  /// Facets in an impostor, and corners in each facet.
  pub(crate) const FACETS: usize = 8;
  pub(crate) const CORNERS: usize = Self::FACETS * 4;
}
