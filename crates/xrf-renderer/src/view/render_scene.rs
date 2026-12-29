use std::sync::Arc;
use std::time::Instant;

use xrf_renderer_contract::RenderLevelSource;
use xrf_streaming::LoadWorkers;

use crate::feature::lighting::lights::asks::light_asks::LightAsks;
use crate::feature::lighting::shadows::atlas::level_light_shadows::LevelLightShadows;
use crate::feature::lighting::shadows::atlas::light_shadow_needs::LightShadowNeeds;
use crate::scene::level::level_scene::LevelScene;

/// Scene of the world with what the features keep for all its views, dropped together.
pub(crate) struct RenderScene {
  pub level: LevelScene,
  /// Shadow faces of the lights, shared by every view.
  pub light_shadows: LevelLightShadows,
}

impl RenderScene {
  /// Creates the scene of `source` on its first frame, with its clock started at `opened` (`LevelScene::new`).
  pub(crate) fn new(
    device: &wgpu::Device,
    view_layout: &wgpu::BindGroupLayout,
    source: Arc<dyn RenderLevelSource>,
    workers: LoadWorkers,
    opened: Instant,
  ) -> Self {
    Self {
      level: LevelScene::new(device, source, workers, opened),
      light_shadows: LevelLightShadows::new(device, view_layout),
    }
  }

  /// Settles the shadow faces every view asked for, the driving view's first, and joins the particle step.
  ///
  /// Runs after every view has prepared its frame and before any finishes it, since each view then fills its particle
  /// quads. The step is joined last, as it may still run.
  pub(crate) fn settle(&mut self, asks: &[&LightAsks]) {
    {
      xrf_profiler::scope!("settle light shadows");

      self.light_shadows.settle(asks, &self.level.lights, &self.level.statics);
    }

    self.level.particles.settle();
  }

  /// Makes the light shadow atlases of a level opening under its host's cover ahead on its loader threads, so its first
  /// drawn frame finds them.
  ///
  /// Follows `LevelScene::advance`, which takes in the cover and the grass.
  pub(crate) fn stage_light_shadows(&mut self, device: &wgpu::Device) {
    let level: &LevelScene = &self.level;

    if !level.is_drawing_skipped() {
      return;
    }

    self.light_shadows.stage_maps(
      device,
      &level.workers,
      LightShadowNeeds {
        is_swaying: !level.statics.list_swaying().is_empty(),
        is_casting: level.grass.is_staged() || level.grass.get_level().is_some(),
      },
    );
  }
}
