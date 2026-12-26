use std::sync::Arc;

use xrf_audio_scene::{AudioSceneConsumer, AudioSceneFrame};

use crate::acoustics::audio_acoustics::AudioAcoustics;
use crate::acoustics::scene::simulation_pace::SimulationPace;
use crate::control::engine::audio_engine::AudioEngine;
use crate::scene::host::audio_asset_source::AudioAssetSource;
use crate::scene::host::audio_scene_geometry::AudioSceneGeometry;
use crate::scene::render::scene::scene_assets::SceneAssets;
use crate::scene::render::scene::scene_render::SceneRender;
use crate::scene::render::scene::scene_tick::SceneTick;

/// Scene open on the control thread, with the source of its frames and of its sounds.
pub(crate) struct ControlScene {
  consumer: AudioSceneConsumer,
  assets: SceneAssets,
  render: SceneRender,
  /// Number of frames taken, which ends the emitters the latest frame no longer names.
  generation: u64,
}

impl ControlScene {
  /// Creates a scene from the frames of `consumer` and the sounds of `assets`, placed by `acoustics`, with the walls of
  /// `geometry` when the host has it, simulated at `pace`.
  pub(crate) fn new(
    consumer: AudioSceneConsumer,
    assets: Arc<dyn AudioAssetSource>,
    acoustics: &AudioAcoustics,
    geometry: Option<Arc<dyn AudioSceneGeometry>>,
    pace: SimulationPace,
  ) -> Self {
    Self {
      consumer,
      assets: SceneAssets::new(assets),
      render: SceneRender::new(acoustics, geometry, pace),
      generation: 0,
    }
  }

  /// Returns the host's id of the scene, from its last frame.
  pub(crate) fn get_scene(&self) -> u32 {
    self.render.get_scene()
  }

  pub(crate) fn get_render(&self) -> &SceneRender {
    &self.render
  }

  /// Returns whether the host dropped the scene's producer and every frame it sent has been taken.
  pub(crate) fn is_closed(&self) -> bool {
    self.consumer.is_closed()
  }

  /// Applies the newest frame the host sent, returns the frames to the host, and advances to the tick's mixer frame.
  pub(crate) fn tick(&mut self, tick: SceneTick<'_>) {
    let mut latest: Option<Box<AudioSceneFrame>> = None;

    while let Some(frame) = self.consumer.take() {
      if let Some(older) = latest.replace(frame) {
        self.consumer.give_back(older);
      }
    }

    if let Some(frame) = latest {
      self.generation += 1;
      self.render.take(&frame, tick.mixer_frame, tick.rate, self.generation);
      self.consumer.give_back(frame);
    }

    self.render.tick(tick, &self.assets, self.generation);
  }

  /// Ends every voice of the scene.
  pub(crate) fn close(&mut self, engine: &mut AudioEngine) {
    self.render.close(engine);
  }
}
