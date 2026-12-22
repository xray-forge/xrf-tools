/// How many triangles the cards are made to hold: a power of two over what their tufts ask, grown at once and shrunk only
/// once many traced frames in a row asked for less. The cards the cascades alone draw thin out past a short way and ask
/// for far less than the traced ones, so a capacity following them would make the cards again, over two milliseconds, as
/// water comes into sight and leaves it; and as only a traced structure's build costs by the capacity, untraced cards
/// keep theirs.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct GrassCardCapacity {
  /// Traced frames in a row whose tufts asked for less than the cards hold.
  slack_frames: u32,
}

impl GrassCardCapacity {
  /// The least and the most triangles the cards hold, and how much more than their tufts asked.
  const LEAST: u32 = 1 << 14;
  const MOST: u32 = 1 << 21;
  const ASKED_MARGIN: f32 = 1.25;
  /// Traced frames in a row the tufts ask for less before the cards shrink.
  pub(crate) const SHRINK_FRAMES: u32 = 600;

  /// Triangles the cards hold this frame, `current` held now, none as nought, and their tufts having last asked for
  /// `asked`, a frame or more ago.
  pub(crate) fn fit(&mut self, current: u32, asked: u32, is_traced: bool) -> u32 {
    let wanted: u32 = ((asked as f32 * Self::ASKED_MARGIN) as u32)
      .next_power_of_two()
      .clamp(Self::LEAST, Self::MOST);

    self.slack_frames = if is_traced && wanted < current {
      self.slack_frames + 1
    } else {
      0
    };

    if self.slack_frames >= Self::SHRINK_FRAMES {
      self.slack_frames = 0;

      wanted
    } else {
      wanted.max(current)
    }
  }
}
