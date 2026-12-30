use xrf_error::{XrfError, XrfResult};

use crate::clip::clip_track::ClipTrack;

/// Source of the keys of a [`crate::ClipSet`]. Only a clip that plays has them read, as keys take far more memory than
/// the file that holds them.
pub trait ClipTrackSource: Send + Sync {
  /// Reads the tracks of the clip at `clip`, one for each of [`crate::ClipSet::bones`].
  ///
  /// # Errors
  ///
  /// Returns an error for keys that cannot be read.
  fn read_tracks(&self, clip: usize) -> XrfResult<Vec<ClipTrack>>;
}

/// Tracks already in memory, by clip.
impl ClipTrackSource for Vec<Vec<ClipTrack>> {
  fn read_tracks(&self, clip: usize) -> XrfResult<Vec<ClipTrack>> {
    self
      .get(clip)
      .cloned()
      .ok_or_else(|| XrfError::not_found(format!("Clip {clip} has no tracks")))
  }
}
