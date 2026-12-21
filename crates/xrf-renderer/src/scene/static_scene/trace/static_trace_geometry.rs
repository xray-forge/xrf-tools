use xrf_renderer_contract::StaticLayout;

use crate::scene::static_scene::trace::static_trace::StaticTrace;

/// One deferred geometry as the level's acceleration structures take it: an index range of the shared index arena over
/// vertices of its layout's arena, and the surface a hit on it is shaded with. A sector's baked section, or an
/// instanced mesh's whole detail, in its own space.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct StaticTraceGeometry {
  pub layout: StaticLayout,
  /// Its first index, in the shared index arena.
  pub first_index: u32,
  pub index_count: u32,
  /// Its geometry's first vertex in its layout's arena, which its indices count from, and how many it has.
  pub vertex_start: u32,
  pub vertex_count: u32,
  pub surface: u32,
  /// Whether its texels at or below its surface's alpha reference are holes a ray passes through.
  pub is_cut_out: bool,
  /// Whether it is a swaying tree's leaves, which a ray towards the sun may leave out (`StaticMaterialType::Foliage`).
  pub is_foliage: bool,
  /// Its first triangle's word in the shared density words (`StaticTraceDensity`); zero when not cut out.
  pub first_density: u32,
}

impl StaticTraceGeometry {
  /// The mask of an instance of its own, which a ray meets it by.
  pub(crate) const fn get_mask(&self) -> u8 {
    if self.is_foliage {
      StaticTrace::FOLIAGE_MASK
    } else {
      StaticTrace::SOLID_MASK
    }
  }

  /// Its size as a structure over it takes it: indexed positions, opaque unless cut out.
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
