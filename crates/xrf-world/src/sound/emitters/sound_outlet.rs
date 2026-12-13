use std::time::Duration;

use xrf_audio_scene::AudioSceneFrame;

use crate::host::sound::sink::world_sound_frame::WorldSoundFrame;
use crate::host::sound::sink::world_sound_sink::WorldSoundSink;

/// How often a scene's sound is sent at most: the audio follows its own clock between frames, so a faster frame rate
/// gains nothing.
const INTERVAL: Duration = Duration::from_nanos(1_000_000_000 / 60);

/// Where a scene's sound frames leave the world for its sink, at most every [`INTERVAL`] of the audio's clock, which
/// runs on while the level's is held, reusing the frames the sink hands back.
pub(crate) struct SoundOutlet {
  sink: Box<dyn WorldSoundSink>,
  /// Frames to fill before the sink has handed any back.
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

  /// Whether a frame is due at `now`, the audio's clock.
  pub(crate) fn is_due(&self, now: Duration) -> bool {
    self.sent_at.is_none_or(|at| now < at || now - at >= INTERVAL)
  }

  /// Sends the next frame whenever it comes, as on the scene's first.
  pub(crate) fn restart(&mut self) {
    self.sent_at = None;
  }

  /// Sends a frame `fill` fills at `now`, out of those handed back where there are any, emptied of what they held.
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
