use serde::Serialize;
use xray_level::{LevelVisual, LevelVisualsChunk};
use xray_ogf::OgfModelType;
use xrf_collections::{BTreeMap, BTreeSet};

/// Counts of the level's visuals by type and drawn geometry.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelVisualsReport {
  total: usize,
  /// Visuals that name a range in the level's shared buffers; a hierarchy visual names none.
  drawable: usize,
  /// Visuals that also have a `level.geomx` range.
  fastpath: usize,
  /// Visuals with their own shader and texture names instead of a shader table entry.
  textured: usize,
  /// Vertices of the drawable visuals, counting a shared vertex once per visual that names it.
  vertices: u64,
  /// Indices of the drawable visuals' triangle lists, three per triangle.
  indices: u64,
  /// Distinct geometry ranges named by the drawable visuals.
  unique_ranges: usize,
  /// Number of visuals of each engine model type, by `MT_*` identifier.
  model_types: BTreeMap<String, usize>,
}

impl LevelVisualsReport {
  /// Formats one visual as a line of verbose output: its type, material and buffer ranges.
  pub(crate) fn describe_visual(index: usize, visual: &LevelVisual) -> String {
    let geometry: String = match &visual.geometry {
      Some(container) => format!(
        "vb {} [{}..{}), ib {} [{}..{}), {} tris",
        container.vertex_buffer_id,
        container.vertex_base,
        container.vertex_base + container.vertex_count,
        container.index_buffer_id,
        container.index_base,
        container.index_base + container.index_count,
        container.get_primitive_count()
      ),
      None => String::from("no geometry"),
    };

    match &visual.texture {
      Some(texture) => format!(
        "[{}] {}, shader {}, texture {}, {}",
        index,
        OgfModelType::label(visual.header.model_type),
        texture.shader_name,
        texture.texture_name,
        geometry
      ),
      None => format!(
        "[{}] {}, shader id {}, {}",
        index,
        OgfModelType::label(visual.header.model_type),
        visual.header.shader_id,
        geometry
      ),
    }
  }

  pub(crate) fn of(visuals: &LevelVisualsChunk) -> Self {
    let mut model_types: BTreeMap<String, usize> = BTreeMap::new();
    let mut ranges: BTreeSet<(u32, u32, u32, u32, u32, u32)> = BTreeSet::new();
    let mut vertices: u64 = 0;
    let mut indices: u64 = 0;

    for visual in &visuals.visuals {
      *model_types
        .entry(OgfModelType::label(visual.header.model_type))
        .or_default() += 1;

      if let Some(geometry) = &visual.geometry {
        vertices += u64::from(geometry.vertex_count);
        indices += u64::from(geometry.index_count);

        ranges.insert((
          geometry.vertex_buffer_id,
          geometry.vertex_base,
          geometry.vertex_count,
          geometry.index_buffer_id,
          geometry.index_base,
          geometry.index_count,
        ));
      }
    }

    Self {
      drawable: visuals.count_drawable(),
      fastpath: visuals.count_fastpath(),
      indices,
      model_types,
      textured: visuals.visuals.iter().filter(|it| it.texture.is_some()).count(),
      total: visuals.visuals.len(),
      unique_ranges: ranges.len(),
      vertices,
    }
  }
}
