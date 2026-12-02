use std::sync::Arc;

use xrf_audio::{AudioAssetSource, AudioSceneFrame, AudioSceneGeometry, AudioSceneProducer};
use xrf_world::{WorldSoundFrame, WorldSoundSink};

use crate::sound::{BurstSoundFrame, BurstSoundTee};

/// Carries a shown level's sound from the world to the audio control thread. Filled frames go to the scene producer,
/// returned frames go back for refilling, and burst frames also go to the tee and are muted on the device.
pub(crate) struct LevelSoundSink {
  producer: AudioSceneProducer,
  tee: BurstSoundTee,
  assets: Arc<dyn AudioAssetSource>,
  geometry: Arc<dyn AudioSceneGeometry>,
  /// Frames the producer had no room for, returned to the world first; the next frame carries everything again.
  #[expect(
    clippy::vec_box,
    reason = "boxed as the producer's rings carry them, so a frame moves between threads by its pointer"
  )]
  refused: Vec<Box<AudioSceneFrame>>,
}

impl LevelSoundSink {
  /// Creates a sink into `producer`, reading sounds through `assets` and walls from `geometry`, copying burst frames to
  /// `tee`.
  pub(crate) fn new(
    producer: AudioSceneProducer,
    tee: BurstSoundTee,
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
    let WorldSoundFrame { mut sound, is_burst } = frame;

    if is_burst {
      if self.tee.is_armed() {
        self.tee.send(BurstSoundFrame {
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
