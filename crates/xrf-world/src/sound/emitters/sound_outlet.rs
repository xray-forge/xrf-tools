use std::time::Duration;

use xrf_audio_scene::AudioSceneFrame;

use crate::host::sound::sink::world_sound_frame::WorldSoundFrame;
use crate::host::sound::sink::world_sound_sink::WorldSoundSink;

/// Shortest time between two sound frames; the audio follows its own clock between them, so a higher rate gains
/// nothing.
const INTERVAL: Duration = Duration::from_nanos(1_000_000_000 / 60);

/// Sender of a scene's sound frames to its sink, at most one per [`INTERVAL`] of the audio's clock.
///
/// That clock runs on while the level's is held. Frames the sink returns are reused.
pub(crate) struct SoundOutlet {
  sink: Box<dyn WorldSoundSink>,
  /// Frames returned by the sink, ready for reuse.
  #[expect(
    clippy::vec_box,
    reason = "boxed as the audio's rings carry them, so a frame moves between threads by its pointer"
  )]
  spare: Vec<Box<AudioSceneFrame>>,
  sent_at: Option<Duration>,
}

impl SoundOutlet {
  pub(crate) fn new(sink: Box<dyn WorldSoundSink>) -> Self {
    Self {
      sink,
      spare: Vec::new(),
      sent_at: None,
    }
  }

  /// Returns whether a frame is due at `now` on the audio's clock.
  pub(crate) fn is_due(&self, now: Duration) -> bool {
    self.sent_at.is_none_or(|at| now < at || now - at >= INTERVAL)
  }

  /// Makes the next frame due at once, as on the scene's first.
  pub(crate) fn restart(&mut self) {
    self.sent_at = None;
  }

  /// Sends a frame at `now` filled by `fill`, reusing a returned frame, emptied, when there is one.
  pub(crate) fn send(&mut self, now: Duration, fill: impl FnOnce(&mut WorldSoundFrame)) {
    while let Some(spent) = self.sink.take_spent() {
      self.spare.push(spent);
    }

    let mut frame: WorldSoundFrame = WorldSoundFrame {
      sound: self.spare.pop().unwrap_or_default(),
      is_sequence: false,
    };

    frame.sound.emitters.clear();
    fill(&mut frame);
    self.sink.send(frame);
    self.sent_at = Some(now);
  }
}
