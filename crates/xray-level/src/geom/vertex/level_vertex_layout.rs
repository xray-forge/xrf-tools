use serde::Serialize;
use xrf_error::{XrfError, XrfResult};

use crate::geom::buffers::level_geom_vertex_buffer::LevelGeomVertexBuffer;
use crate::geom::buffers::level_geom_vertex_element::LevelGeomVertexElement;
use crate::geom::vertex::level_vertex_coordinate::LevelVertexCoordinate;

/// Offsets of a level vertex's attributes, and the quantization of its base coordinate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelVertexLayout {
  /// Bytes one vertex occupies; every element placed here fits inside.
  stride: u32,
  position: u16,
  normal: Option<u16>,
  tangent: Option<u16>,
  binormal: Option<u16>,
  texture_coordinate: Option<LevelVertexCoordinate>,
  lightmap_coordinate: Option<u16>,
  color: Option<u16>,
}

impl LevelVertexLayout {
  /// `D3DDECLUSAGE_POSITION`.
  pub(crate) const USAGE_POSITION: u8 = 0;
  /// `D3DDECLUSAGE_NORMAL`.
  pub(crate) const USAGE_NORMAL: u8 = 3;
  /// `D3DDECLUSAGE_TEXCOORD`.
  pub(crate) const USAGE_TEXCOORD: u8 = 5;
  /// `D3DDECLUSAGE_TANGENT`.
  pub(crate) const USAGE_TANGENT: u8 = 6;
  /// `D3DDECLUSAGE_BINORMAL`.
  pub(crate) const USAGE_BINORMAL: u8 = 7;
  /// `D3DDECLUSAGE_COLOR`.
  pub(crate) const USAGE_COLOR: u8 = 10;

  /// `D3DDECLTYPE_FLOAT3`.
  pub(crate) const KIND_FLOAT3: u8 = 2;
  /// `D3DDECLTYPE_D3DCOLOR`.
  pub(crate) const KIND_D3DCOLOR: u8 = 4;
  /// `D3DDECLTYPE_SHORT2`.
  pub(crate) const KIND_SHORT2: u8 = 6;
  /// `D3DDECLTYPE_SHORT4`.
  pub(crate) const KIND_SHORT4: u8 = 7;

  /// Shorts in a baked surface's base coordinate element, `SHORT2`.
  pub const BASE_COORDINATE_SHORTS: usize = 2;

  /// Shorts in a tree's base coordinate element, `SHORT4`: the coordinate, then the wind terms.
  pub const TREE_COORDINATE_SHORTS: usize = 4;

  /// Divisor of a base coordinate; `unpack_tc_base` scales by `32.0 / 32768.0` (`common_functions.h`).
  pub const BASE_QUANT: f32 = 1024.0;

  /// Divisor of a lightmap coordinate; `unpack_tc_lmap` scales by `1.0 / 32768.0` (`common_functions.h`).
  pub const LIGHTMAP_QUANT: f32 = 32768.0;

  /// Divisor of a tree's coordinate; `FTreeVisual_quant` is `32768 / FTreeVisual_tile`, and the tile is 16
  /// (`FTreeVisual.h`).
  pub const TREE_QUANT: f32 = 2048.0;

  /// Divisor of the low byte in a tangent's or binormal's alpha: the 255 of the engine's `unpack_D3DCOLOR`, not the
  /// 255.5 the compiler multiplied by.
  pub const BASE_FRACTION: f32 = 255.0;

  /// Creates the layout of a buffer's declaration.
  ///
  /// # Errors
  ///
  /// Returns an error when the declaration names a type `D3DDECLTYPE` does not, has no position, or stores an attribute
  /// in a type xrLC never uses for it.
  pub fn of(buffer: &LevelGeomVertexBuffer) -> XrfResult<Self> {
    Self::of_declaration(&buffer.declaration)
  }

  /// Creates the layout of a declaration.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::of`] does.
  pub fn of_declaration(declaration: &[LevelGeomVertexElement]) -> XrfResult<Self> {
    let stride: u32 = LevelGeomVertexElement::get_vertex_size(declaration, LevelGeomVertexBuffer::VERTEX_STREAM)
      .ok_or_else(|| XrfError::invalid("Unexpected level vertex declaration naming a type D3DDECLTYPE does not"))?;

    let mut layout: Self = Self {
      binormal: None,
      color: None,
      lightmap_coordinate: None,
      normal: None,
      position: 0,
      stride,
      tangent: None,
      texture_coordinate: None,
    };
    let mut has_position: bool = false;

    for element in declaration {
      if !element.is_fed_from(LevelGeomVertexBuffer::VERTEX_STREAM) {
        continue;
      }

      match (element.usage, element.usage_index, element.kind) {
        (Self::USAGE_POSITION, 0, Self::KIND_FLOAT3) => {
          layout.position = element.offset;
          has_position = true;
        }
        (Self::USAGE_NORMAL, 0, Self::KIND_D3DCOLOR) => layout.normal = Some(element.offset),
        (Self::USAGE_TANGENT, 0, Self::KIND_D3DCOLOR) => layout.tangent = Some(element.offset),
        (Self::USAGE_BINORMAL, 0, Self::KIND_D3DCOLOR) => layout.binormal = Some(element.offset),
        (Self::USAGE_COLOR, 0, Self::KIND_D3DCOLOR) => layout.color = Some(element.offset),
        (Self::USAGE_TEXCOORD, 0, kind @ (Self::KIND_SHORT2 | Self::KIND_SHORT4)) => {
          layout.texture_coordinate = Some(LevelVertexCoordinate {
            is_tree: kind == Self::KIND_SHORT4,
            offset: element.offset,
          });
        }
        (Self::USAGE_TEXCOORD, 1, Self::KIND_SHORT2) => layout.lightmap_coordinate = Some(element.offset),
        (usage, index, kind) => {
          return Err(XrfError::unsupported(format!(
            "Unexpected level vertex element, usage {usage} index {index} of type {kind}, which xrLC does not write"
          )));
        }
      }
    }

    if !has_position {
      return Err(XrfError::invalid(
        "Unexpected level vertex declaration carrying no position",
      ));
    }

    Ok(layout)
  }

  /// Returns whether the buffer is the fast path's, which holds only positions.
  pub const fn is_fastpath(&self) -> bool {
    self.normal.is_none() && self.texture_coordinate.is_none()
  }

  /// Returns whether the buffer's surfaces are lit from a lightmap rather than from baked vertex colour.
  pub const fn is_lightmapped(&self) -> bool {
    self.lightmap_coordinate.is_some()
  }

  /// Returns whether the buffer holds tree geometry, whose coordinate element also has wind terms.
  pub const fn is_tree(&self) -> bool {
    matches!(self.texture_coordinate, Some(coordinate) if coordinate.is_tree)
  }

  /// Returns the divisor of this buffer's base coordinates.
  pub const fn get_base_quant(&self) -> f32 {
    if self.is_tree() {
      Self::TREE_QUANT
    } else {
      Self::BASE_QUANT
    }
  }

  /// Rebuilds a base coordinate from its 16-bit part and the low byte in a tangent's or binormal's alpha.
  pub fn rebuild_coordinate(&self, primary: i16, fraction: u8) -> f32 {
    (f32::from(primary) + f32::from(fraction) / Self::BASE_FRACTION) / self.get_base_quant()
  }

  /// Returns the bytes one vertex occupies.
  pub const fn get_stride(&self) -> u32 {
    self.stride
  }

  /// Returns the shorts in the base coordinate element, four for a tree and two for a baked surface.
  pub const fn get_texture_coordinate_shorts(&self) -> usize {
    if self.is_tree() {
      Self::TREE_COORDINATE_SHORTS
    } else {
      Self::BASE_COORDINATE_SHORTS
    }
  }

  /// Returns the byte offset of the position in a vertex.
  pub const fn get_position_offset(&self) -> u16 {
    self.position
  }

  /// Returns the byte offset of the normal, or `None` for the fast path.
  pub const fn get_normal_offset(&self) -> Option<u16> {
    self.normal
  }

  /// Returns the byte offset of the tangent, whose alpha holds the low byte of the base `u`.
  pub const fn get_tangent_offset(&self) -> Option<u16> {
    self.tangent
  }

  /// Returns the byte offset of the binormal, whose alpha holds the low byte of the base `v`.
  pub const fn get_binormal_offset(&self) -> Option<u16> {
    self.binormal
  }

  /// Returns the byte offset of the base texture coordinate.
  pub const fn get_texture_coordinate_offset(&self) -> Option<u16> {
    match self.texture_coordinate {
      Some(coordinate) => Some(coordinate.offset),
      None => None,
    }
  }

  /// Returns the byte offset of the lightmap coordinate.
  pub const fn get_lightmap_coordinate_offset(&self) -> Option<u16> {
    self.lightmap_coordinate
  }

  /// Returns the byte offset of the baked vertex colour.
  pub const fn get_color_offset(&self) -> Option<u16> {
    self.color
  }

  /// Returns the most elements a declaration may hold.
  pub const fn get_maximum_elements() -> usize {
    LevelGeomVertexElement::MAXIMUM_LENGTH
  }
}
