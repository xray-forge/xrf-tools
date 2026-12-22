/// How far a cascade's fit has strayed from the fit its map was drawn at, followed frame by frame, which tells how soon
/// the map stops holding: a redraw asked for ahead of that has frames to be placed on, while one asked for once the map
/// no longer holds must be drawn at once. A turning camera strays every cascade by about the same share of its width a
/// frame, so without the warning they all stop holding on one frame.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CascadeStray {
  /// The share of what its map holds that it had strayed by the last frame (`SunCascade::get_strayed`).
  share: f32,
}

impl CascadeStray {
  /// Takes this frame's `share`, and answers in how many frames, one at least, the map no longer holds at the pace it
  /// strayed since the last; none while it does not stray.
  pub(crate) fn follow(&mut self, share: f32) -> Option<u32> {
    let pace: f32 = share - std::mem::replace(&mut self.share, share);

    (pace > 0.0).then(|| (((1.0 - share).max(0.0) / pace) as u32).saturating_add(1))
  }
}
