use serde::{Deserialize, Serialize};
use xrf_math::{Vector2d, Vector3d};

use crate::geom::vertex::level_vertex_color::LevelVertexColor;
use crate::geom::vertex::level_vertex_direction::LevelVertexDirection;

/// One decoded vertex of a level's render geometry.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelVertex {
  pub position: Vector3d,
  pub normal: Vector3d,
  /// Authored tangent, absent for a declaration without one.
  pub tangent: Option<Vector3d>,
  /// Authored binormal, present with the tangent.
  pub binormal: Option<Vector3d>,
  /// Base texture coordinate, rebuilt from its 16-bit part and the low byte in the tangent's or binormal's alpha.
  pub texture_coordinate: Vector2d,
  /// Lightmap coordinate, for a surface lit from a lightmap.
  pub lightmap_coordinate: Option<Vector2d>,
  /// Baked vertex colour, for a surface lit from vertex colour.
  pub color: Option<LevelVertexColor>,
  /// Hemisphere term of the vertex, from the normal's alpha byte.
  pub hemi: u8,
}

impl LevelVertex {
  /// Byte of a direction's x in a `D3DCOLOR` element, its red: the element is stored blue, green, red, alpha.
  pub const DIRECTION_X: usize = 2;

  /// Byte of a direction's y, the green.
  pub const DIRECTION_Y: usize = 1;

  /// Byte of a direction's z, the blue.
  pub const DIRECTION_Z: usize = 0;

  /// Byte of the extra value beside a direction, the alpha.
  pub const DIRECTION_EXTRA: usize = 3;

  /// Decodes a `D3DCOLOR`-packed direction and the extra byte in its alpha.
  pub fn decode_direction(bytes: [u8; 4]) -> LevelVertexDirection {
    LevelVertexDirection {
      direction: Vector3d {
        x: f32::from(bytes[Self::DIRECTION_X]) / 127.5 - 1.0,
        y: f32::from(bytes[Self::DIRECTION_Y]) / 127.5 - 1.0,
        z: f32::from(bytes[Self::DIRECTION_Z]) / 127.5 - 1.0,
      },
      extra: bytes[Self::DIRECTION_EXTRA],
    }
  }

  /// Decodes a `D3DCOLOR` element as red, green, blue and the sun term.
  pub const fn decode_color(bytes: [u8; 4]) -> LevelVertexColor {
    LevelVertexColor {
      r: bytes[Self::DIRECTION_X],
      g: bytes[Self::DIRECTION_Y],
      b: bytes[Self::DIRECTION_Z],
      sun: bytes[Self::DIRECTION_EXTRA],
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_math::Vector3d;

  use crate::geom::vertex::level_vertex::LevelVertex;
  use crate::geom::vertex::level_vertex_color::LevelVertexColor;
  use crate::geom::vertex::level_vertex_direction::LevelVertexDirection;

  #[test]
  fn test_direction_decodes_the_bytes_in_the_order_they_are_written() {
    // Blue, green, red, alpha: x comes from the third byte.
    let decoded: LevelVertexDirection = LevelVertex::decode_direction([0, 128, 255, 42]);
    let direction: Vector3d = decoded.direction;

    assert!((direction.x - 1.0).abs() < 0.01, "x is the red byte");
    assert!(direction.y.abs() < 0.01, "y is the green byte");
    assert!((direction.z + 1.0).abs() < 0.01, "z is the blue byte");
    assert_eq!(decoded.extra, 42);
  }

  #[test]
  fn test_direction_round_trips_the_encoding_the_compiler_uses() {
    for component in [-1.0_f32, -0.5, 0.0, 0.5, 1.0] {
      let encoded: u8 = ((component + 1.0) * 127.5) as u8;
      let direction: Vector3d = LevelVertex::decode_direction([0, 0, encoded, 0]).direction;

      assert!(
        (direction.x - component).abs() < 0.01,
        "component {component} decoded as {}",
        direction.x
      );
    }
  }

  #[test]
  fn test_color_takes_the_same_byte_order_as_a_direction() {
    assert_eq!(
      LevelVertex::decode_color([1, 2, 3, 4]),
      LevelVertexColor {
        r: 3,
        g: 2,
        b: 1,
        sun: 4
      }
    );
  }
}
