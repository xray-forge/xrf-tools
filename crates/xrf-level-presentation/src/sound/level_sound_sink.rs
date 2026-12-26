use std::sync::Arc;

use xrf_audio::{AudioAssetSource, AudioSceneFrame, AudioSceneGeometry, AudioSceneProducer};
use xrf_world::{WorldSoundFrame, WorldSoundSink};

use crate::sound::{SequenceSoundFrame, SequenceSoundTee};

/// Sink carrying a shown level's sound frames from the world to the audio control thread.
///
/// Sequence frames are also copied to an armed tee, and are muted on the device.
pub(crate) struct LevelSoundSink {
  producer: AudioSceneProducer,
  tee: SequenceSoundTee,
  assets: Arc<dyn AudioAssetSource>,
  geometry: Arc<dyn AudioSceneGeometry>,
  /// Frames the producer had no room for, returned first for refilling; the next frame carries the full state again.
  #[expect(
    clippy::vec_box,
    reason = "boxed as the producer's rings carry them, so a frame moves between threads by its pointer"
  )]
  refused: Vec<Box<AudioSceneFrame>>,
}

impl LevelSoundSink {
  /// Creates a sink into `producer` that copies sequence frames, with `assets` and `geometry`, to `tee`.
  pub(crate) fn new(
    producer: AudioSceneProducer,
    tee: SequenceSoundTee,
    assets: Arc<dyn AudioAssetSource>,
    geometry: Arc<dyn AudioSceneGeometry>,
  ) -> Self {
    Self {
      producer,
      tee,
      assets,
      geometry,
      refused: Vec::new(),
    }
  }
}

impl WorldSoundSink for LevelSoundSink {
  fn send(&mut self, frame: WorldSoundFrame) {
    let WorldSoundFrame { mut sound, is_sequence } = frame;

    if is_sequence {
      if self.tee.is_armed() {
        self.tee.send(SequenceSoundFrame {
          frame: sound.clone(),
          assets: Arc::clone(&self.assets),
          geometry: Arc::clone(&self.geometry),
        });
      }

      sound.is_audible = false;
    }

    if let Err(refused) = self.producer.send(sound) {
      self.refused.push(refused);
    }
  }

  fn take_spent(&mut self) -> Option<Box<AudioSceneFrame>> {
    self.refused.pop().or_else(|| self.producer.take_spent())
  }
}
