use crate::clip::clip_mark::ClipMark;

/// Playback of a clip: its rate, speed, blends and marks. Its keys are read apart, by [`crate::ClipTrackSource`].
#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
  pub name: String,
  /// Frames keyed in a second.
  pub frame_rate: f32,
  /// Number of frames keyed, the first at zero.
  pub frame_count: u32,
  /// Times faster than it is keyed that it plays.
  pub speed: f32,
  /// Weight it gains in a second while it comes in.
  pub blend_in_rate: f32,
  /// Weight that what it replaces loses in a second.
  pub blend_out_rate: f32,
  /// Whether it starts again at its end, instead of holding there.
  pub is_looped: bool,
  /// Index of the mask whose bones alone it moves, or `None` for the whole body. A skeleton that plays several sets
  /// counts in the masks of the first set that has any.
  pub mask: Option<u16>,
  pub marks: Vec<ClipMark>,
}

impl Clip {
  /// Returns the time of `frame` from the start, in seconds.
  pub fn get_frame_time(&self, frame: u32) -> f32 {
    frame as f32 * (1.0 / self.frame_rate)
  }

  /// Returns the length as keyed, in seconds. It counts the frame after the last key, which a glTF animation of the same
  /// keys does not.
  pub fn get_length(&self) -> f32 {
    self.get_frame_time(self.frame_count)
  }
}
