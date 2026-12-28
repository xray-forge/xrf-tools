use serde::Serialize;
use xray_ogf::{OgfGeometryContainerChunk, OgfModelType};
use xrf_collections::BTreeMap;
use xrf_math::Aabb;

use crate::geom::buffers::level_geom_vertex_buffer::LevelGeomVertexBuffer;
use crate::geom::vertex::level_vertex::LevelVertex;
use crate::geom::vertex::level_vertex_layout::LevelVertexLayout;
use crate::verify::level_geometry_layout_kind::LevelGeometryLayoutKind;

/// Largest deviation of a stored normal's length from one. A larger one means the wrong element was read, not rounding.
const NORMAL_LENGTH_TOLERANCE: f32 = 0.1;

/// Counts of a level's geometry, sectors and lights.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelGeometryStats {
  pub visuals: usize,
  pub drawable_visuals: usize,
  pub fastpath_visuals: usize,
  pub vertices: u64,
  pub indices: u64,
  pub shader_entries: usize,
  /// Number of visuals of each engine model type, by `MT_*` identifier.
  pub model_types: BTreeMap<String, usize>,
  /// Number of visuals stored in each kind of vertex declaration.
  pub layouts: BTreeMap<LevelGeometryLayoutKind, usize>,
  /// Box around every decoded position.
  pub bounds: Option<Aabb>,
  /// Decoded normals whose length is not near one.
  pub stray_normals: u64,
  /// Widest base texture coordinate decoded; the quantization allows up to 32 tiles.
  pub widest_coordinate: f32,
  pub sectors: usize,
  pub portals: usize,
  /// Portals named by sectors; a portal joining two sectors counts twice.
  pub sector_portal_references: usize,
  pub lights: usize,
  /// Visuals reached from sector roots; one reached by two sectors counts twice.
  pub sector_visuals: usize,
  /// Drawable visuals no sector reaches, which sector culling never draws.
  pub orphaned_drawables: usize,
  /// Drawable visuals reached from more than one sector.
  pub shared_drawables: usize,
  /// Whether the level has a directional light, which the loader keeps as the sun.
  pub has_sun: bool,
}

impl LevelGeometryStats {
  /// Counts one visual by its model type.
  ///
  /// A type already counted is found by its static name, so only the first of each allocates its key.
  pub(crate) fn record_visual(&mut self, model_type: u8) {
    self.visuals += 1;

    let known: Option<&mut usize> = OgfModelType::from_raw(model_type)
      .map(OgfModelType::name)
      .and_then(|name| self.model_types.get_mut(name));

    match known {
      Some(count) => *count += 1,
      None => *self.model_types.entry(OgfModelType::label(model_type)).or_default() += 1,
    }
  }

  /// Adds a visual's vertices and indices from the ordinary buffers.
  pub(crate) fn record_drawable(&mut self, container: &OgfGeometryContainerChunk) {
    self.drawable_visuals += 1;
    self.vertices += u64::from(container.vertex_count);
    self.indices += u64::from(container.index_count);
  }

  /// Counts a visual's vertex declaration, and returns whether it has a normal.
  pub(crate) fn record_layout(&mut self, buffer: &LevelGeomVertexBuffer) -> bool {
    *self.layouts.entry(LevelGeometryLayoutKind::of(buffer)).or_default() += 1;

    LevelVertexLayout::of(buffer).is_ok_and(|layout| layout.get_normal_offset().is_some())
  }

  /// Adds one decoded vertex to the bounds, the stray normals and the widest coordinate.
  pub(crate) fn record_vertex(&mut self, vertex: &LevelVertex, has_normal: bool) {
    match &mut self.bounds {
      Some(bounds) => bounds.include_point(&vertex.position),
      None => self.bounds = Some(Aabb::of_point(&vertex.position)),
    }

    if has_normal && (vertex.normal.length() - 1.0).abs() > NORMAL_LENGTH_TOLERANCE {
      self.stray_normals += 1;
    }

    self.widest_coordinate = self
      .widest_coordinate
      .max(vertex.texture_coordinate.x.abs())
      .max(vertex.texture_coordinate.y.abs());
  }
}
