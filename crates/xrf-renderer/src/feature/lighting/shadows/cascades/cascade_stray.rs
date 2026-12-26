/// Tracks how far a cascade's fit has strayed from the fit its map was drawn at, to predict when the map stops holding.
///
/// A redraw asked for ahead can be spread over frames, while one asked for too late must be drawn at once. A turning
/// camera strays every cascade at about the same rate, so without the warning they would all redraw on one frame.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CascadeStray {
  /// Share of the map's margin it had strayed by the last frame (`SunCascade::get_strayed`).
  share: f32,
}

impl CascadeStray {
  /// Takes this frame's `share` and returns the frames, at least one, until the map stops holding at the current pace;
  /// `None` while it does not stray.
  pub(crate) fn follow(&mut self, share: f32) -> Option<u32> {
    let pace: f32 = share - std::mem::replace(&mut self.share, share);

    (pace > 0.0).then(|| (((1.0 - share).max(0.0) / pace) as u32).saturating_add(1))
  }
}
