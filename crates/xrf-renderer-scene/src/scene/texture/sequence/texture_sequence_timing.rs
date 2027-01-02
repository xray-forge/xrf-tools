use xrf_renderer_contract::RenderTextureSequence;

/// Timing of a sequence: one frame every `frame_ms`, looping, or back and forth when it plays ping-pong.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct TextureSequenceTiming {
  /// Whole milliseconds a frame.
  pub frame_ms: u32,
  /// Whether it plays forward then back, showing each end frame twice in a row.
  pub is_ping_pong: bool,
}

impl From<&RenderTextureSequence> for TextureSequenceTiming {
  fn from(sequence: &RenderTextureSequence) -> Self {
    Self {
      frame_ms: sequence.frame_ms,
      is_ping_pong: sequence.is_ping_pong,
    }
  }
}

impl TextureSequenceTiming {
  /// Returns the frame, of `count`, shown `elapsed_ms` into the clock.
  pub(crate) fn get_frame(self, elapsed_ms: u64, count: u32) -> u32 {
    let count: u64 = u64::from(count.max(1));
    let frame: u64 = elapsed_ms / u64::from(self.frame_ms.max(1));

    let shown: u64 = if self.is_ping_pong {
      let id: u64 = frame % (count * 2);

      if id >= count { count - 1 - id % count } else { id }
    } else {
      frame % count
    };

    shown as u32
  }
}
