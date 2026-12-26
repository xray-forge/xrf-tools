use serde::Serialize;

/// Place of a texture's typical colour in the albedo range of real, unlit materials.
///
/// A colour darker than charcoal or brighter than fresh snow is light or shade painted into the texture, which the
/// renderer then lights a second time.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AlbedoVerdict {
  /// Darker than any common material: charcoal and fresh asphalt reflect about 0.04.
  Dark,
  /// Within the range of unlit materials.
  Within,
  /// Brighter than any common material: fresh snow reflects about 0.8 to 0.9.
  Bright,
}

impl AlbedoVerdict {
  /// Darkest plausible linear luminance of an unlit material.
  pub const FLOOR: f64 = 0.03;
  /// Brightest plausible linear luminance of an unlit material.
  pub const CEILING: f64 = 0.9;

  /// Returns the verdict of a linear luminance.
  pub fn of(luminance: f64) -> Self {
    if luminance < Self::FLOOR {
      Self::Dark
    } else if luminance > Self::CEILING {
      Self::Bright
    } else {
      Self::Within
    }
  }
}
