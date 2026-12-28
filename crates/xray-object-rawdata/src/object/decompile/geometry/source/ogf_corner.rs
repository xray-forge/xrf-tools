use xray_level::{DetailVertex, LevelVertex};
use xray_ogf::{OgfStaticVertex, OgfVertex};
use xrf_error::{XrfError, XrfResult};
use xrf_math::{Vector2d, Vector3d};

use crate::object::decompile::geometry::source::bone_influences::BoneInfluences;
use crate::object::decompile::geometry::source::normal_precision::NormalPrecision;

/// Corner of a compiled triangle as stored in an OGF, a level or a detail model.
///
/// The normal is zero where none is stored.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct OgfCorner {
  pub(crate) position: Vector3d,
  pub(crate) normal: Vector3d,
  pub(crate) normal_precision: NormalPrecision,
  pub(crate) texture_coordinate: Vector2d,
  pub(crate) influences: BoneInfluences,
}

impl OgfCorner {
  /// Distance from a whole number of tiles within which two texture coordinates are one, the 1/1024 step of a level.
  const TEXTURE_TOLERANCE: f32 = 1.0 / 1024.0;

  /// Returns whether both corners carry one smoothed normal; true where either stores none.
  pub(crate) fn has_normal_of(&self, other: &Self) -> bool {
    self.is_near(&self.normal, &other.normal, other).unwrap_or(true)
  }

  /// Returns whether this normal is the other's turned around, as in a two-sided copy; false where either stores none.
  pub(crate) fn has_normal_opposite(&self, other: &Self) -> bool {
    self.is_near(&self.normal, &-&other.normal, other).unwrap_or(false)
  }

  /// Finds the whole tiles the texture is moved by from this corner to `other`, or `None` where they map to other
  /// places.
  ///
  /// An export moves the coordinates of each child by whole tiles, so one mapping can come back moved.
  pub(crate) fn find_tiles_to(&self, other: &Self) -> Option<[f32; 2]> {
    let find = |own: f32, other: f32| -> Option<f32> {
      // Some exporters wrote no number for a face they could not map.
      if own.is_nan() && other.is_nan() {
        return Some(0.0);
      }

      let (distance, tiles): (f32, f32) = (other - own, (other - own).round());

      ((distance - tiles).abs() <= Self::TEXTURE_TOLERANCE).then_some(tiles)
    };

    Some([
      find(self.texture_coordinate.x, other.texture_coordinate.x)?,
      find(self.texture_coordinate.y, other.texture_coordinate.y)?,
    ])
  }

  /// Returns the corner halfway to `other` in position and texture coordinate, following this corner's bones.
  ///
  /// It keeps this normal where both carry one smoothed normal, else takes the unit middle of the two.
  pub(crate) fn interpolate(&self, other: &Self) -> Self {
    let normal: Vector3d = if self.has_normal_of(other) {
      self.normal
    } else {
      let sum: Vector3d = &self.normal + &other.normal;
      let length: f32 = sum.length();

      if length.is_normal() { &sum / length } else { self.normal }
    };

    Self {
      position: &(&self.position + &other.position) * 0.5,
      normal,
      normal_precision: self.normal_precision,
      texture_coordinate: Vector2d::new(
        f32::midpoint(self.texture_coordinate.x, other.texture_coordinate.x),
        f32::midpoint(self.texture_coordinate.y, other.texture_coordinate.y),
      ),
      influences: self.influences,
    }
  }

  /// Returns whether the corner stores a normal, which one of a detail model does not.
  pub(crate) fn has_normal(&self) -> bool {
    self.normal_precision != NormalPrecision::Unstored
  }

  /// Returns the position bits and the followed bones, the key of a welded point.
  ///
  /// The export copied one float into every corner split from a point. The weights stay out, since children of
  /// different link layouts round them differently, and [`BoneInfluences::is_alike`] tells the points of one key apart.
  pub(crate) fn get_weld_key(&self) -> [u32; 3 + BoneInfluences::CAPACITY] {
    let bones: [u32; BoneInfluences::CAPACITY] = self.influences.get_bone_key();

    [
      self.position.x.to_bits(),
      self.position.y.to_bits(),
      self.position.z.to_bits(),
      bones[0],
      bones[1],
      bones[2],
      bones[3],
    ]
  }

  /// Returns whether `first` and `second` are one normal within the coarser precision of this corner and `other`.
  ///
  /// Returns `None` where either stores no normal.
  fn is_near(&self, first: &Vector3d, second: &Vector3d, other: &Self) -> Option<bool> {
    let tolerance: f32 = self.normal_precision.get_tolerance_with(other.normal_precision)?;

    Some(
      (first.x - second.x).abs() <= tolerance
        && (first.y - second.y).abs() <= tolerance
        && (first.z - second.z).abs() <= tolerance,
    )
  }
}

/// Skinned vertex, with the bones named by its links.
impl From<&OgfVertex> for OgfCorner {
  fn from(vertex: &OgfVertex) -> Self {
    Self {
      position: vertex.position,
      normal: vertex.normal,
      normal_precision: NormalPrecision::Float,
      texture_coordinate: Vector2d::new(vertex.texture_u, vertex.texture_v),
      influences: BoneInfluences::of_links(&vertex.links),
    }
  }
}

/// Static vertex with its normal and first texture coordinate set (`D3DFVF_XYZ | D3DFVF_NORMAL | D3DFVF_TEX1`).
impl TryFrom<&OgfStaticVertex> for OgfCorner {
  type Error = XrfError;

  /// # Errors
  ///
  /// Returns an error for a layout without a normal or a two-component first coordinate set, which no editable object
  /// was exported to.
  fn try_from(vertex: &OgfStaticVertex) -> XrfResult<Self> {
    let normal: Vector3d = vertex
      .normal
      .ok_or_else(|| XrfError::unsupported("A static OGF child whose vertices store no normal"))?;
    let texture_coordinate: Vector2d = match vertex.texture_coordinates.list_sets().next() {
      Some([u, v]) => Vector2d::new(*u, *v),
      _ => {
        return Err(XrfError::unsupported(
          "A static OGF child whose vertices store no two-component texture coordinate",
        ));
      }
    };

    Ok(Self {
      position: vertex.position,
      normal,
      normal_precision: NormalPrecision::Float,
      texture_coordinate,
      influences: BoneInfluences::NONE,
    })
  }
}

/// Level vertex, its normal stored a byte a component in `level.geom`.
impl From<&LevelVertex> for OgfCorner {
  fn from(vertex: &LevelVertex) -> Self {
    Self {
      position: vertex.position,
      normal: vertex.normal,
      normal_precision: NormalPrecision::Byte,
      texture_coordinate: vertex.texture_coordinate,
      influences: BoneInfluences::NONE,
    }
  }
}

/// Detail model vertex, which stores a position and a texture coordinate but no normal.
impl From<&DetailVertex> for OgfCorner {
  fn from(vertex: &DetailVertex) -> Self {
    Self {
      position: vertex.position,
      normal: Vector3d::ZERO,
      normal_precision: NormalPrecision::Unstored,
      texture_coordinate: Vector2d::new(vertex.u, vertex.v),
      influences: BoneInfluences::NONE,
    }
  }
}
