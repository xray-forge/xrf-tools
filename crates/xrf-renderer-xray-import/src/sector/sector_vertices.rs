use xray_level::{LevelVertex, LevelVertexBytes, LevelVertexLayout, LevelVertexPayload};
use xrf_error::{XrfError, XrfResult};
use xrf_math::{Aabb, Vector3d};
use xrf_renderer_contract::{StaticVertex, VertexLayout};
use xrf_visual::convert_vector;

/// Vertices of a sector's geometry, in the words that the renderer draws from and in its space.
///
/// Shorts and bytes are copied as stored, for the shaders to decode.
#[derive(Debug)]
pub(crate) struct SectorVertices {
  layout: VertexLayout,
  words: Vec<u32>,
}

impl SectorVertices {
  /// Creates a list with room for `count` vertices, so that filling it copies and wastes no memory.
  pub(crate) fn with_capacity(layout: VertexLayout, count: usize) -> Self {
    Self {
      layout,
      words: Vec::with_capacity(count * VertexLayout::STRIDE as usize),
    }
  }

  /// Returns the layout in which the vertices of a declaration are drawn.
  pub(crate) const fn layout_of(declared: &LevelVertexLayout) -> VertexLayout {
    if declared.is_tree() {
      VertexLayout::Tree
    } else {
      VertexLayout::Baked
    }
  }

  pub(crate) const fn get_layout(&self) -> VertexLayout {
    self.layout
  }

  /// Returns the number of vertices, which is the first index of the next range.
  pub(crate) const fn get_count(&self) -> u32 {
    (self.words.len() / VertexLayout::STRIDE as usize) as u32
  }

  pub(crate) fn get_words(&self) -> &[u32] {
    &self.words
  }

  pub(crate) fn into_words(self) -> Vec<u32> {
    self.words
  }

  /// Returns the box around the vertices that `indices` name, or `None` when they name none.
  pub(crate) fn get_indexed_bounds(&self, indices: &[u32]) -> Option<Aabb> {
    Aabb::from_points(
      indices
        .iter()
        .filter_map(|index| StaticVertex::read_position(&self.words, *index))
        .map(Vector3d::from),
    )
  }

  /// Appends a range of stored vertices.
  ///
  /// # Errors
  ///
  /// Returns an error, appending nothing, when the range is drawn in another layout.
  pub(crate) fn push(&mut self, payload: &LevelVertexPayload) -> XrfResult {
    if Self::layout_of(payload.get_layout()) != self.layout {
      return Err(XrfError::unsupported(format!(
        "stores its base coordinate as {} shorts, which the {:?} layout has no room for",
        payload.get_layout().get_texture_coordinate_shorts(),
        self.layout
      )));
    }

    for vertex in payload.vertices() {
      self.words.extend_from_slice(&self.pack_vertex(&vertex));
    }

    Ok(())
  }

  /// Packs one vertex, with a neutral value for what its declaration lacks.
  fn pack_vertex(&self, vertex: &LevelVertexBytes<'_>) -> [u32; VertexLayout::STRIDE as usize] {
    let position: Vector3d = convert_vector(&vertex.get_position());
    let [u, v, sway_u, sway_v]: [i16; LevelVertexLayout::TREE_COORDINATE_SHORTS] =
      vertex.get_texture_coordinate().unwrap_or_default();
    let mut words: [u32; VertexLayout::STRIDE as usize] = [0; VertexLayout::STRIDE as usize];

    words[VertexLayout::POSITION..VertexLayout::BINORMAL]
      .copy_from_slice(&[position.x, position.y, position.z].map(f32::to_bits));
    words[VertexLayout::BINORMAL] = Self::pack_direction(vertex.get_binormal(), VertexLayout::NEUTRAL_BINORMAL);
    words[VertexLayout::NORMAL] = Self::pack_direction(vertex.get_normal(), VertexLayout::NEUTRAL_NORMAL);
    words[VertexLayout::TANGENT] = Self::pack_direction(vertex.get_tangent(), VertexLayout::NEUTRAL_TANGENT);
    words[VertexLayout::UV] = Self::pack_shorts([u, v]);
    words[VertexLayout::EXTRA] = match self.layout {
      VertexLayout::Tree => Self::pack_shorts([sway_u, sway_v]),
      // A surface without a lightmap has its baked light in the vertex instead.
      VertexLayout::Baked | VertexLayout::Model => vertex
        .get_lightmap_coordinate()
        .map(Self::pack_shorts)
        .or_else(|| vertex.get_color().map(u32::from_le_bytes))
        .unwrap_or(0),
    };

    words
  }

  /// Packs a stored direction with its z negated: `(255 - b) / 127.5 - 1` is exactly `-(b / 127.5 - 1)`.
  fn pack_direction(stored: Option<[u8; 4]>, neutral: u32) -> u32 {
    stored.map_or(neutral, |mut bytes| {
      bytes[LevelVertex::DIRECTION_Z] = u8::MAX - bytes[LevelVertex::DIRECTION_Z];

      u32::from_le_bytes(bytes)
    })
  }

  const fn pack_shorts([low, high]: [i16; 2]) -> u32 {
    low.cast_unsigned() as u32 | ((high.cast_unsigned() as u32) << 16)
  }
}
