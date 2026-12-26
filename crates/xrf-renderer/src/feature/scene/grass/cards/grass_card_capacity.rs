/// Triangle capacity of the cards: a power of two over what their tufts ask, grown at once and shrunk after many traced
/// frames of lower demand.
///
/// Untraced cards ask for far less, since they thin out, but keep their capacity: only a traced structure's build costs
/// by it, and remaking the cards whenever water comes into sight takes over a tenth of a 60 Hz
/// frame.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct GrassCardCapacity {
  /// Consecutive traced frames whose tufts asked for less than the capacity.
  slack_frames: u32,
}

impl GrassCardCapacity {
  /// Least and most triangles of the cards, and the slack over what the tufts asked.
  const LEAST: u32 = 1 << 14;
  const MOST: u32 = 1 << 21;
  const ASKED_MARGIN: f32 = 1.25;
  /// Consecutive traced frames of lower demand before the cards shrink.
  pub(crate) const SHRINK_FRAMES: u32 = 600;

  /// Returns the capacity for this frame, from `current` (0 without cards) and the triangles last `asked` for, a frame
  /// or more ago.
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
