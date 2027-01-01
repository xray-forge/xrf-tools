use std::ops::Range;

use xrf_collections::HashMap;
use xrf_renderer_contract::{StaticGeometryWords, StaticMeshRange, StaticSector, StaticVertex, VertexLayout};

use crate::contract::level::world_surface_geometry::WorldSurfaceGeometry;
use crate::contract::level::world_surface_span::WorldSurfaceSpan;

/// Indices sampled per draw when measuring a coordinate's range.
const SPAN_SAMPLES: usize = 2048;

/// Geometry drawn by each shader table entry of a level, counted per sector as the loader packs it.
#[derive(Default)]
pub(crate) struct SurfaceTally {
  entries: HashMap<u16, WorldSurfaceGeometry>,
}

impl SurfaceTally {
  /// Measures one packed sector: its sections, and each mesh once per place it stands in at full detail.
  pub(crate) fn measure(sector: &StaticSector) -> Self {
    let mut tally: Self = Self::default();

    for section in &sector.sections {
      let indices: &Range<u32> = &section.range.indices;

      tally.add(
        section.surface.material,
        section.mesh_count,
        indices.len() as u32 / 3,
        Self::measure_span(VertexLayout::Baked, &sector.baked, indices),
      );
    }

    // A mesh's coordinates are measured once however many places it stands in. At full detail it draws its first band.
    for mesh in &sector.meshes {
      let Some(StaticMeshRange { indices, .. }) = mesh.bands.first() else {
        continue;
      };
      let places: u32 = mesh.places.len() as u32;

      tally.add(
        mesh.surface.material,
        places,
        (indices.len() as u32 / 3).saturating_mul(places),
        Self::measure_span(mesh.layout, &mesh.geometry, indices),
      );
    }

    tally
  }

  pub(crate) fn merge(&mut self, other: Self) {
    for (shader_id, geometry) in other.entries {
      self
        .entries
        .entry(shader_id)
        .or_insert_with(|| WorldSurfaceGeometry::new(shader_id))
        .merge(&geometry);
    }
  }

  /// Lists every entry that draws something, by shader id.
  pub(crate) fn list(&self) -> Vec<WorldSurfaceGeometry> {
    let mut listed: Vec<WorldSurfaceGeometry> = self.entries.values().copied().collect();

    listed.sort_unstable_by_key(|geometry| geometry.shader_id);

    listed
  }

  fn add(&mut self, shader_id: u16, drawables: u32, triangles: u32, drawn: Option<WorldSurfaceSpan>) {
    self
      .entries
      .entry(shader_id)
      .or_insert_with(|| WorldSurfaceGeometry::new(shader_id))
      .add(drawables, triangles, drawn);
  }

  /// Measures the range of one draw's base coordinate, sampled across its `indices`; `None` for a draw without any.
  fn measure_span(
    layout: VertexLayout,
    geometry: &StaticGeometryWords,
    indices: &Range<u32>,
  ) -> Option<WorldSurfaceSpan> {
    let stride: usize = (indices.len() / SPAN_SAMPLES).max(1);

    geometry
      .indices
      .get(indices.start as usize..indices.end as usize)?
      .iter()
      .step_by(stride)
      .map(|index| StaticVertex::read(layout, &geometry.words, *index).uv)
      .filter(|uv| uv.is_finite())
      .map(|uv| WorldSurfaceSpan::at(uv.x, uv.y))
      .reduce(WorldSurfaceSpan::merge)
  }
}
