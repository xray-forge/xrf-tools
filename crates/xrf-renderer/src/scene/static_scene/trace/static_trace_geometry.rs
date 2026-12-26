use xrf_renderer_contract::StaticLayout;

use crate::scene::static_scene::trace::static_trace::StaticTrace;

/// Deferred geometry for the acceleration structures: an index range, its vertices, and the surface that shades a hit.
///
/// It is a sector's baked section, or an instanced mesh at full detail in its own space.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct StaticTraceGeometry {
  pub layout: StaticLayout,
  /// First index in the shared index arena.
  pub first_index: u32,
  pub index_count: u32,
  /// First vertex in the layout's arena, to which the indices are relative, and the vertex count.
  pub vertex_start: u32,
  pub vertex_count: u32,
  pub surface: u32,
  /// Whether texels at or below the surface's alpha reference are holes for a ray.
  pub is_cut_out: bool,
  /// Whether it is a swaying tree's leaves (`StaticMaterialType::Foliage`), which a sun ray may leave out.
  pub is_foliage: bool,
  /// Density word of its first triangle (`StaticTraceDensity`); zero when not cut out.
  pub first_density: u32,
}

impl StaticTraceGeometry {
  /// Returns the ray mask of its instances.
  pub(crate) const fn get_mask(&self) -> u8 {
    if self.is_foliage {
      StaticTrace::FOLIAGE_MASK
    } else {
      StaticTrace::SOLID_MASK
    }
  }

  /// Returns its size for a structure build: indexed positions, opaque unless cut out.
  pub(crate) fn get_size(&self) -> wgpu::BlasTriangleGeometrySizeDescriptor {
    wgpu::BlasTriangleGeometrySizeDescriptor {
      vertex_format: wgpu::VertexFormat::Float32x3,
      vertex_count: self.vertex_count,
      index_format: Some(wgpu::IndexFormat::Uint32),
      index_count: Some(self.index_count),
      flags: if self.is_cut_out {
        wgpu::AccelerationStructureGeometryFlags::empty()
      } else {
        wgpu::AccelerationStructureGeometryFlags::OPAQUE
      },
    }
  }
}
