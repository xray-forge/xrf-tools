use xray_level::{LevelVertex, LevelVertexBytes, LevelVertexLayout, LevelVertexPayload};
use xrf_error::{XrfError, XrfResult};
use xrf_math::Vector3d;

use crate::data::sector::sector_attributes::SectorAttributes;
use crate::data::sector::sector_geometry::SectorGeometry;
use crate::data::visual::bounds::visual_bounds::VisualBounds;
use crate::data::visual::geometry::visual_section::VisualSection;
use crate::pack::buffer::visual_buffer_builder::VisualBufferBuilder;
use crate::pack::buffer::visual_cluster_table::VisualClusterTable;
use crate::pack::visual_conversion::convert_vector;

/// Vertex arrays of a sector under construction: positions in renderer space, everything else as xrLC wrote it.
#[derive(Debug)]
pub(crate) struct SectorVertexArrays {
  attributes: SectorAttributes,
  /// Shorts per base coordinate, the same for every declaration packed here.
  uv_components: u32,
  positions: Vec<f32>,
  normals: Vec<u8>,
  tangents: Vec<u8>,
  binormals: Vec<u8>,
  uvs: Vec<i16>,
  lightmap_uvs: Vec<i16>,
  colors: Vec<u8>,
}

impl SectorVertexArrays {
  /// Shorts per baked base coordinate.
  pub(crate) const BAKED_UV_COMPONENTS: u32 = LevelVertexLayout::BASE_COORDINATE_SHORTS as u32;

  /// Direction of a vertex whose declaration has none: as close to a zero vector as bytes allow, with a zero fourth
  /// byte.
  const NEUTRAL_DIRECTION: [u8; 4] = [128, 128, 128, 0];

  /// Colour of a vertex whose declaration has none: no baked light and full sun.
  const NEUTRAL_COLOR: [u8; 4] = [0, 0, 0, 255];

  /// Lightmap coordinate of a vertex whose declaration has none.
  const NEUTRAL_LIGHTMAP: [i16; 2] = [0, 0];

  pub(crate) fn new(attributes: SectorAttributes, uv_components: u32) -> Self {
    Self {
      attributes,
      binormals: Vec::new(),
      colors: Vec::new(),
      lightmap_uvs: Vec::new(),
      normals: Vec::new(),
      positions: Vec::new(),
      tangents: Vec::new(),
      uv_components,
      uvs: Vec::new(),
    }
  }

  /// Returns the number of shorts per base coordinate in a declaration.
  pub(crate) const fn uv_components_of(layout: &LevelVertexLayout) -> u32 {
    layout.get_texture_coordinate_shorts() as u32
  }

  /// Returns the number of packed vertices, which is the first index of the next range.
  pub(crate) fn get_vertex_count(&self) -> u32 {
    (self.positions.len() / 3) as u32
  }

  /// Appends a range of stored vertices, converted to renderer space.
  ///
  /// Positions are decoded. Directions keep their bytes except z, which becomes `255 - b`; that negates it exactly,
  /// since `(255 - b) / 127.5 - 1` is `-(b / 127.5 - 1)`.
  ///
  /// # Errors
  ///
  /// Returns an error, packing nothing, when the range has another number of shorts per base coordinate than the
  /// arrays.
  pub(crate) fn push(&mut self, payload: &LevelVertexPayload) -> XrfResult {
    let layout: &LevelVertexLayout = payload.get_layout();
    let uv_components: usize = self.uv_components as usize;

    if self.attributes.uvs
      && layout.get_texture_coordinate_offset().is_some()
      && Self::uv_components_of(layout) != self.uv_components
    {
      return Err(XrfError::unsupported(format!(
        "stores its base coordinate as {} shorts beside geometry storing {}, which one mesh cannot draw both of",
        Self::uv_components_of(layout),
        self.uv_components
      )));
    }

    // Filled one array at a time, each reserved once: choosing attributes per vertex and growing the arrays took 0.33
    // of the time to pack a terrain sector of millions of vertices.
    let count: usize = payload.len();

    self.positions.reserve(count * 3);
    self.positions.extend(payload.vertices().flat_map(|vertex| {
      let position: Vector3d = convert_vector(&vertex.get_position());

      [position.x, position.y, position.z]
    }));

    if self.attributes.normals {
      Self::push_directions(&mut self.normals, payload, |vertex| vertex.get_normal());
    }

    if self.attributes.tangents {
      Self::push_directions(&mut self.tangents, payload, |vertex| vertex.get_tangent());
    }

    if self.attributes.binormals {
      Self::push_directions(&mut self.binormals, payload, |vertex| vertex.get_binormal());
    }

    if self.attributes.uvs {
      self.uvs.reserve(count * uv_components);

      for vertex in payload.vertices() {
        let shorts: [i16; LevelVertexLayout::TREE_COORDINATE_SHORTS] =
          vertex.get_texture_coordinate().unwrap_or_default();

        self.uvs.extend_from_slice(&shorts[..uv_components]);
      }
    }

    if self.attributes.lightmap_uvs {
      self.lightmap_uvs.reserve(count * 2);
      // The renderer reads both from one word, so a vertex lit by its own colour holds that colour here.
      self.lightmap_uvs.extend(payload.vertices().flat_map(|vertex| {
        vertex
          .get_lightmap_coordinate()
          .or_else(|| vertex.get_color().map(Self::pack_color))
          .unwrap_or(Self::NEUTRAL_LIGHTMAP)
      }));
    }

    if self.attributes.colors {
      self.colors.reserve(count * 4);
      self.colors.extend(
        payload
          .vertices()
          .flat_map(|vertex| vertex.get_color().unwrap_or(Self::NEUTRAL_COLOR)),
      );
    }

    Ok(())
  }

  /// Returns every packed position in renderer space.
  pub(crate) fn get_positions(&self) -> &[[f32; 3]] {
    self.positions.as_chunks::<3>().0
  }

  /// Returns the extent of the packed positions, or `None` when there are none.
  pub(crate) fn get_bounds(&self) -> Option<VisualBounds> {
    VisualBounds::from_positions(self.positions.as_chunks::<3>().0.iter().map(|[x, y, z]| Vector3d {
      x: *x,
      y: *y,
      z: *z,
    }))
  }

  /// Returns the extent of the positions that `indices` reach, or `None` when they reach none.
  pub(crate) fn get_indexed_bounds(&self, indices: &[u32]) -> Option<VisualBounds> {
    let positions: &[[f32; 3]] = self.positions.as_chunks::<3>().0;

    VisualBounds::from_positions(
      indices
        .iter()
        .filter_map(move |index| positions.get(*index as usize))
        .map(|[x, y, z]| Vector3d { x: *x, y: *y, z: *z }),
    )
  }

  /// Writes the arrays and the indices into the buffer and returns their sections.
  pub(crate) fn write_into(
    &self,
    indices: &[u32],
    clusters: &VisualClusterTable,
    builder: &mut VisualBufferBuilder,
  ) -> SectorGeometry {
    SectorGeometry {
      vertex_count: self.get_vertex_count(),
      index_count: indices.len() as u32,
      positions: builder.push_f32_section(&self.positions),
      normals: Self::push_bytes(builder, self.attributes.normals, &self.normals),
      tangents: Self::push_bytes(builder, self.attributes.tangents, &self.tangents),
      binormals: Self::push_bytes(builder, self.attributes.binormals, &self.binormals),
      uvs: self.attributes.uvs.then(|| builder.push_i16_section(&self.uvs)),
      uv_components: if self.attributes.uvs { self.uv_components } else { 0 },
      lightmap_uvs: self
        .attributes
        .lightmap_uvs
        .then(|| builder.push_i16_section(&self.lightmap_uvs)),
      colors: Self::push_bytes(builder, self.attributes.colors, &self.colors),
      indices: builder.push_u32_section(indices),
      clusters: clusters.write_into(builder),
    }
  }

  fn push_bytes(builder: &mut VisualBufferBuilder, declared: bool, values: &[u8]) -> Option<VisualSection> {
    declared.then(|| builder.push_u8_section(values))
  }

  /// Returns a colour's four bytes as the two shorts of a lightmap coordinate.
  const fn pack_color([blue, green, red, sun]: [u8; 4]) -> [i16; 2] {
    [i16::from_le_bytes([blue, green]), i16::from_le_bytes([red, sun])]
  }

  /// Appends one direction of every vertex, four bytes each with z negated, or the neutral one where a vertex has none.
  fn push_directions(
    values: &mut Vec<u8>,
    payload: &LevelVertexPayload,
    direction: impl Fn(&LevelVertexBytes<'_>) -> Option<[u8; 4]>,
  ) {
    values.reserve(payload.len() * 4);
    values.extend(payload.vertices().flat_map(|vertex| {
      let Some(mut bytes) = direction(&vertex) else {
        return Self::NEUTRAL_DIRECTION;
      };

      bytes[LevelVertex::DIRECTION_Z] = u8::MAX - bytes[LevelVertex::DIRECTION_Z];

      bytes
    }));
  }
}
