use crate::decode::sound_channels::SoundChannels;
use crate::decode::stream::stream_reader::StreamReader;
use crate::voice::cursor::stereo_frame::StereoFrame;

/// Position of a voice in a stream, with the four frames around the playing one taken from the ring.
#[derive(Debug)]
pub(crate) struct StreamCursor {
  reader: StreamReader,
  /// Frames around the playing one: `[previous, current, next, after]`.
  window: [StereoFrame; 4],
  /// Position of the next output frame between `current` and `next`.
  fraction: f64,
  /// Frames of the window filled since the voice started, up to the three from `current` on.
  filled: usize,
  /// Frames taken from the stream since its start.
  taken: u64,
  /// Silent frames added after the stream drained, so its last frames pass through the window.
  tail: u8,
}

impl StreamCursor {
  /// Silent frames needed for the stream's last frame to pass through `current`.
  const TAIL: u8 = 3;

  pub(crate) fn new(reader: StreamReader) -> Self {
    Self {
      reader,
      window: [StereoFrame::SILENCE; 4],
      fraction: 0.0,
      filled: 0,
      taken: 0,
      tail: 0,
    }
  }

  pub(crate) fn get_sample_rate(&self) -> u32 {
    self.reader.get_sample_rate()
  }

  pub(crate) fn get_channels(&self) -> SoundChannels {
    self.reader.get_channels()
  }

  /// Returns the source frame playing now, wrapped into the sound for a looping stream.
  pub(crate) fn get_frame(&self) -> u64 {
    let frames_count: u64 = self.reader.get_frames_count().max(1);
    let played: u64 = self.taken.saturating_sub(self.filled as u64);

    (self.reader.get_start_frame() + played) % frames_count
  }

  /// Fills `out` with the next frames, `step` source frames apart, in the stream's own channels. Returns `false` once
  /// the stream has drained and played out.
  ///
  /// While frames are not decoded yet, the output is silent and the position holds.
  pub(crate) fn render(&mut self, out: &mut [f32], step: f64) -> bool {
    let channels: usize = self.get_channels().get_count();

    if !self.fill() || !self.catch_up() {
      out.fill(0.0);

      return !self.is_played_out();
    }

    for at in 0..out.len() / channels {
      let [previous, current, next, after] = self.window;
      let t: f32 = self.fraction as f32;

      // A mono stream is interpolated in its one channel.
      if channels == 1 {
        out[at] = StereoFrame::hermite_sample(previous.left, current.left, next.left, after.left, t);
      } else {
        StereoFrame::hermite(previous, current, next, after, t).write(out, channels, at);
      }

      if !self.step(step) {
        out[(at + 1) * channels..].fill(0.0);

        return !self.is_played_out();
      }
    }

    true
  }

  /// Advances `frames` output frames, `step` source frames apart, without rendering, for a silent voice. Returns
  /// `false` once the stream has drained and played out.
  ///
  /// While frames are not decoded yet, the position holds.
  pub(crate) fn skip(&mut self, frames: usize, step: f64) -> bool {
    if !self.fill() || !self.catch_up() {
      return !self.is_played_out();
    }

    for _ in 0..frames {
      if !self.step(step) {
        return !self.is_played_out();
      }
    }

    true
  }

  /// Advances `step` source frames, and returns whether the frames were available.
  fn step(&mut self, step: f64) -> bool {
    self.fraction += step;

    while self.fraction >= 1.0 {
      if !self.advance() {
        return false;
      }

      self.fraction -= 1.0;
    }

    true
  }

  /// Takes the frames an earlier step was short of, and returns whether they were available. A block after a stall then
  /// reads between `current` and `next`, never past them.
  fn catch_up(&mut self) -> bool {
    self.step(0.0)
  }

  /// Fills the window from `current` on, and returns whether it is full.
  fn fill(&mut self) -> bool {
    while self.filled < 3 {
      let Some(frame) = self.take() else {
        return false;
      };

      self.window[1 + self.filled] = frame;
      self.filled += 1;
    }

    true
  }

  /// Advances the window one frame, and returns whether a frame was available.
  fn advance(&mut self) -> bool {
    let Some(frame) = self.take() else {
      return false;
    };

    self.window.rotate_left(1);
    self.window[3] = frame;

    true
  }

  /// Takes the stream's next frame, then [`Self::TAIL`] silent ones once it has drained. Returns `None` when no frame
  /// is ready or the tail is over.
  fn take(&mut self) -> Option<StereoFrame> {
    if let Some(frame) = self.reader.pop_frame() {
      self.taken += 1;
      return Some(frame);
    }

    if self.reader.is_drained() && self.tail < Self::TAIL {
      self.tail += 1;
      return Some(StereoFrame::SILENCE);
    }

    None
  }

  fn is_played_out(&self) -> bool {
    self.reader.is_drained() && self.tail >= Self::TAIL
  }
}
