use std::time::Duration;

use serde::Serialize;

/// Counts of what a texture description run wrote and what a non-strict one skipped.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DescriptionSpriteResult {
  #[serde(with = "xrf_units::duration_ms")]
  pub duration: Duration,
  /// Described files written: a packed sheet, or an unpacked sheet's directory of sprites.
  pub files: u32,
  /// Described files skipped: an unpacked sheet that could not be read, or a packed one without a readable sprite.
  pub skipped_files: u32,
  /// Sprites placed into a sheet, or written out of one.
  pub sprites: u32,
  /// Sprites skipped because they could not be read or did not fit their sheet.
  pub skipped_sprites: u32,
}

impl DescriptionSpriteResult {
  /// Creates the result of one written file.
  pub(crate) fn written(sprites: u32, skipped_sprites: u32) -> Self {
    Self {
      files: 1,
      sprites,
      skipped_sprites,
      ..Self::default()
    }
  }

  /// Creates the result of one skipped file, `skipped_sprites` of its sprites having been looked for.
  pub(crate) fn skipped(skipped_sprites: u32) -> Self {
    Self {
      skipped_files: 1,
      skipped_sprites,
      ..Self::default()
    }
  }

  /// Returns the summed counts; the duration is the whole run's and is set afterwards.
  pub(crate) fn merged(self, other: Self) -> Self {
    Self {
      duration: self.duration,
      files: self.files + other.files,
      skipped_files: self.skipped_files + other.skipped_files,
      sprites: self.sprites + other.sprites,
      skipped_sprites: self.skipped_sprites + other.skipped_sprites,
    }
  }
}
