use xrf_game_overlay::OverlayImageLease;

/// Where one of `GamePictures` stands.
pub(crate) enum GamePicture {
  /// Asked of the worker.
  Making,
  /// Leased, last asked for at update `used`.
  Shown { lease: OverlayImageLease, used: u64 },
  /// Never shown: it could not be made. Not asked again until the pictures start over.
  Failed,
}
