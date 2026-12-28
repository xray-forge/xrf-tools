use xrf_bytes::LittleEndian;
use xrf_math::{Vector2d, Vector3d};

use crate::geom::vertex::level_vertex::LevelVertex;
use crate::geom::vertex::level_vertex_direction::LevelVertexDirection;
use crate::geom::vertex::level_vertex_layout::LevelVertexLayout;
use crate::geom::vertex::level_vertex_stored::LevelVertexStored;

/// One stored vertex, read through the layout of its declaration.
#[derive(Clone, Copy, Debug)]
pub struct LevelVertexBytes<'a> {
  layout: &'a LevelVertexLayout,
  /// Exactly one stride, so every element the layout places is sliced without a check.
  bytes: &'a [u8],
}

impl<'a> LevelVertexBytes<'a> {
  /// Iterates the vertices of `bytes`, which must be whole strides of `layout`.
  pub(crate) fn each(layout: &'a LevelVertexLayout, bytes: &'a [u8]) -> impl Iterator<Item = Self> {
    debug_assert!(
      bytes.len().is_multiple_of(layout.get_stride() as usize),
      "a payload holds whole vertices"
    );

    bytes
      .chunks_exact(layout.get_stride() as usize)
      .map(move |vertex| Self::new(layout, vertex))
  }

  /// Creates a vertex of `layout` over `bytes`, exactly one stride.
  fn new(layout: &'a LevelVertexLayout, bytes: &'a [u8]) -> Self {
    debug_assert_eq!(bytes.len(), layout.get_stride() as usize, "a vertex is one stride");

    Self { layout, bytes }
  }

  /// Returns the position.
  pub fn get_position(&self) -> Vector3d {
    let at: usize = usize::from(self.layout.get_position_offset());

    Vector3d {
      x: LittleEndian::read_f32(&self.bytes[at..at + 4]),
      y: LittleEndian::read_f32(&self.bytes[at + 4..at + 8]),
      z: LittleEndian::read_f32(&self.bytes[at + 8..at + 12]),
    }
  }

  /// Returns the normal's `D3DCOLOR` bytes, the fourth the hemisphere term, or `None` for the fast path.
  pub fn get_normal(&self) -> Option<[u8; 4]> {
    self.layout.get_normal_offset().map(|offset| self.take_four(offset))
  }

  /// Returns the tangent's `D3DCOLOR` bytes, the fourth the low byte of the base `u`.
  pub fn get_tangent(&self) -> Option<[u8; 4]> {
    self.layout.get_tangent_offset().map(|offset| self.take_four(offset))
  }

  /// Returns the binormal's `D3DCOLOR` bytes, the fourth the low byte of the base `v`.
  pub fn get_binormal(&self) -> Option<[u8; 4]> {
    self.layout.get_binormal_offset().map(|offset| self.take_four(offset))
  }

  /// Returns the baked colour's `D3DCOLOR` bytes, the fourth the sun term.
  pub fn get_color(&self) -> Option<[u8; 4]> {
    self.layout.get_color_offset().map(|offset| self.take_four(offset))
  }

  /// Returns the base coordinate's stored shorts: a tree's coordinate and wind terms, or a baked surface's coordinate
  /// and two zeroes.
  pub fn get_texture_coordinate(&self) -> Option<[i16; LevelVertexLayout::TREE_COORDINATE_SHORTS]> {
    let offset: u16 = self.layout.get_texture_coordinate_offset()?;
    let mut shorts: [i16; LevelVertexLayout::TREE_COORDINATE_SHORTS] = [0; LevelVertexLayout::TREE_COORDINATE_SHORTS];

    for (index, short) in shorts
      .iter_mut()
      .take(self.layout.get_texture_coordinate_shorts())
      .enumerate()
    {
      *short = self.take_short(usize::from(offset) + index * 2);
    }

    Some(shorts)
  }

  /// Returns the lightmap coordinate's two stored shorts.
  pub fn get_lightmap_coordinate(&self) -> Option<[i16; 2]> {
    self.layout.get_lightmap_coordinate_offset().map(|offset| {
      let at: usize = usize::from(offset);

      [self.take_short(at), self.take_short(at + 2)]
    })
  }

  /// Returns every element as stored, for [`LevelVertexStored::write_into`] to write back.
  pub fn get_stored(&self) -> LevelVertexStored {
    LevelVertexStored {
      position: self.get_position(),
      normal: self.get_normal(),
      tangent: self.get_tangent(),
      binormal: self.get_binormal(),
      color: self.get_color(),
      texture_coordinate: self.get_texture_coordinate(),
      lightmap_coordinate: self.get_lightmap_coordinate(),
    }
  }

  /// Decodes the vertex into the values xrLC quantized.
  pub fn decode(&self) -> LevelVertex {
    let normal: LevelVertexDirection = self.get_normal().map_or(
      LevelVertexDirection {
        direction: Vector3d::new(0.0, 0.0, 0.0),
        extra: 0,
      },
      LevelVertex::decode_direction,
    );
    let tangent: Option<LevelVertexDirection> = self.get_tangent().map(LevelVertex::decode_direction);
    let binormal: Option<LevelVertexDirection> = self.get_binormal().map(LevelVertex::decode_direction);

    // The low byte of a base coordinate is in the tangent's or binormal's alpha. A tree has both elements but adds
    // neither: `deffer_tree_*.vs` scales `I.tc` by `consts` alone.
    let fraction = |decoded: &Option<LevelVertexDirection>| match decoded {
      Some(decoded) if !self.layout.is_tree() => decoded.extra,
      _ => 0,
    };
    let (fraction_u, fraction_v): (u8, u8) = (fraction(&tangent), fraction(&binormal));

    LevelVertex {
      binormal: binormal.map(|decoded| decoded.direction),
      color: self.get_color().map(LevelVertex::decode_color),
      hemi: normal.extra,
      lightmap_coordinate: self.get_lightmap_coordinate().map(|[u, v]| {
        Vector2d::new(
          f32::from(u) / LevelVertexLayout::LIGHTMAP_QUANT,
          f32::from(v) / LevelVertexLayout::LIGHTMAP_QUANT,
        )
      }),
      normal: normal.direction,
      position: self.get_position(),
      tangent: tangent.map(|decoded| decoded.direction),
      texture_coordinate: self.get_texture_coordinate().map_or(Vector2d::ZERO, |[u, v, ..]| {
        Vector2d::new(
          self.layout.rebuild_coordinate(u, fraction_u),
          self.layout.rebuild_coordinate(v, fraction_v),
        )
      }),
    }
  }

  /// Returns the four bytes of a `D3DCOLOR` element.
  fn take_four(&self, offset: u16) -> [u8; 4] {
    let at: usize = usize::from(offset);
    let mut bytes: [u8; 4] = [0; 4];

    bytes.copy_from_slice(&self.bytes[at..at + 4]);

    bytes
  }

  /// Returns one signed 16-bit component of a coordinate element, at byte `at` of the vertex.
  fn take_short(&self, at: usize) -> i16 {
    LittleEndian::read_i16(&self.bytes[at..at + 2])
  }
}
