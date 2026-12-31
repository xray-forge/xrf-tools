use xrf_visual::{SectorGeometry, VisualMesh, VisualSection};

use crate::model::section_bytes::get_section_bytes;
use crate::model::vertex_layout::VertexLayout;

/// Packing of geometry into the vertex words of the static arenas.
pub struct StaticVertexWords;

impl StaticVertexWords {
  /// Packs a sector geometry's vertices into `VertexLayout::STRIDE` words each.
  ///
  /// Shorts and bytes are copied as packed words for the vertex shader to decode, and a missing attribute gets a
  /// neutral value.
  pub fn pack_vertex_words(layout: VertexLayout, geometry: &SectorGeometry, buffer: &[u8]) -> Vec<u32> {
    let count: usize = geometry.vertex_count as usize;
    let words = |section: &Option<VisualSection>| -> Option<&[u8]> {
      section.as_ref().map(|section| get_section_bytes(buffer, section))
    };
    let binormals: Option<&[u8]> = words(&geometry.binormals);
    let normals: Option<&[u8]> = words(&geometry.normals);
    let tangents: Option<&[u8]> = words(&geometry.tangents);
    let uv_words: usize = (geometry.uv_components as usize / 2).max(1);
    let uvs: Option<&[u8]> = words(&geometry.uvs);
    let lightmap_uvs: Option<&[u8]> = words(&geometry.lightmap_uvs);
    // Vertex-lit geometry has no lightmap coordinate, so that word holds its baked light.
    let colors: Option<&[u8]> = words(&geometry.colors);
    let positions: &[u8] = get_section_bytes(buffer, &geometry.positions);
    let mut packed: Vec<u32> = Vec::with_capacity(count * VertexLayout::STRIDE as usize);

    for vertex in 0..count {
      let mut words: [u32; VertexLayout::STRIDE as usize] = [0; VertexLayout::STRIDE as usize];

      for axis in 0..3 {
        words[VertexLayout::POSITION + axis] = Self::read_word(Some(positions), vertex, 3, axis).unwrap_or(0);
      }

      words[VertexLayout::BINORMAL] =
        Self::read_word(binormals, vertex, 1, 0).unwrap_or(VertexLayout::NEUTRAL_BINORMAL);
      words[VertexLayout::NORMAL] = Self::read_word(normals, vertex, 1, 0).unwrap_or(VertexLayout::NEUTRAL_NORMAL);
      words[VertexLayout::TANGENT] = Self::read_word(tangents, vertex, 1, 0).unwrap_or(VertexLayout::NEUTRAL_TANGENT);
      words[VertexLayout::UV] = Self::read_word(uvs, vertex, uv_words, 0).unwrap_or(0);
      // A sector has baked and tree geometry only, never models.
      words[VertexLayout::EXTRA] = if layout == VertexLayout::Tree {
        Self::read_word(uvs, vertex, uv_words, 1).unwrap_or(0)
      } else {
        Self::read_word(lightmap_uvs, vertex, 1, 0)
          .or_else(|| Self::read_word(colors, vertex, 1, 0))
          .unwrap_or(0)
      };

      packed.extend_from_slice(&words);
    }

    packed
  }

  /// Packs a spawned model's posed vertices, already in renderer space, into `VertexLayout::STRIDE` words each.
  ///
  /// After the position come binormal, normal and tangent, packed by [`VertexLayout::pack_direction`], then the base
  /// coordinate as two floats.
  pub(crate) fn pack_model_words(mesh: &VisualMesh) -> Vec<u32> {
    let mut packed: Vec<u32> = Vec::with_capacity(mesh.positions.len() * VertexLayout::STRIDE as usize);

    for ((((position, binormal), normal), tangent), [u, v]) in mesh
      .positions
      .iter()
      .zip(&mesh.binormals)
      .zip(&mesh.normals)
      .zip(&mesh.tangents)
      .zip(&mesh.uvs)
    {
      let mut words: [u32; VertexLayout::STRIDE as usize] = [0; VertexLayout::STRIDE as usize];

      words[VertexLayout::POSITION..VertexLayout::BINORMAL].copy_from_slice(&position.map(f32::to_bits));
      words[VertexLayout::BINORMAL] = VertexLayout::pack_direction(*binormal);
      words[VertexLayout::NORMAL] = VertexLayout::pack_direction(*normal);
      words[VertexLayout::TANGENT] = VertexLayout::pack_direction(*tangent);
      words[VertexLayout::UV] = u.to_bits();
      words[VertexLayout::EXTRA] = v.to_bits();
      packed.extend_from_slice(&words);
    }

    packed
  }

  /// Returns the greatest distance of a tree's vertices from its foot, each weighted by its rigidity.
  ///
  /// Multiplied by the wind's amplitude, it gives the farthest lean of any vertex before the place's scale.
  pub fn measure_sway_reach(geometry: &SectorGeometry, buffer: &[u8]) -> f32 {
    let uv_words: usize = (geometry.uv_components as usize / 2).max(1);
    let uvs: Option<&[u8]> = geometry.uvs.as_ref().map(|section| get_section_bytes(buffer, section));
    let positions: &[u8] = get_section_bytes(buffer, &geometry.positions);

    (0..geometry.vertex_count as usize)
      .map(|vertex| {
        let rigidity: f32 =
          Self::read_word(uvs, vertex, uv_words, 1).map_or(0.0, |word| f32::from((word as u16).cast_signed()) / 2048.0);
        let position: [f32; 3] =
          [0, 1, 2].map(|axis| f32::from_bits(Self::read_word(Some(positions), vertex, 3, axis).unwrap_or(0)));
        let length: f32 = position.iter().map(|it| it * it).sum::<f32>().sqrt();

        length * rigidity.abs()
      })
      .filter(|reach| reach.is_finite())
      .fold(0.0, f32::max)
  }

  fn read_word(bytes: Option<&[u8]>, vertex: usize, per_vertex: usize, word: usize) -> Option<u32> {
    let start: usize = (vertex * per_vertex + word) * 4;

    bytes
      .and_then(|bytes| bytes.get(start..start + 4))
      .map(|it| u32::from_le_bytes([it[0], it[1], it[2], it[3]]))
  }
}
