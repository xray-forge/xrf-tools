use xrf_renderer_contract::{
  RenderAntialiasing, RenderAppliedReport, RenderPoolUse, RenderStaticReport, RenderViewOptions,
};

use crate::feature::image::present::present_uniform::PresentUniform;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::view::scene_features::SceneFeatures;
use crate::view::scene_view::SceneView;
use crate::view::view_reports::ViewReports;

impl SceneView {
  /// Takes the reports of the view's recent frames: counts read back since the last report, the particles' simulation,
  /// and the settings resolved from `options`.
  ///
  /// Only the scene's driving view (`is_driving`) resets the simulation's mean.
  pub(crate) fn take_reports(
    &mut self,
    scene: &mut LevelScene,
    options: &RenderViewOptions,
    is_driving: bool,
  ) -> ViewReports {
    let antialiasing: RenderAntialiasing = self
      .features
      .resolve
      .get_temporal()
      .or(self.stages.image.get_antialiasing())
      .unwrap_or(RenderAntialiasing::None);

    ViewReports {
      static_draws: self.take_static_report(scene),
      lights: self.features.lights.take_report(),
      particles: scene
        .particles
        .take_report(self.features.particles.get_drawn(), is_driving),
      drawables: vec![self.features.grass.take_report()],
      meter: self.stages.effects.take_meter_reading(),
      render_size: self.get_render_size(),
      output_size: self.targets.as_ref().map(|_| self.features.resolve.get_resolved()),
      antialiasing,
      is_ray_reconstructed: self.shared.resolve.is_ray_reconstructed,
      applied: self.describe_applied(options, antialiasing),
    }
  }

  /// Returns the size the scene is rendered at, once the targets exist.
  pub(crate) fn get_render_size(&self) -> Option<(u32, u32)> {
    self.targets.as_ref().map(|it| (it.width, it.height))
  }

  /// Returns this frame's uniform for the window's present pass.
  pub(crate) fn get_present_uniform(&self) -> &PresentUniform {
    self.features.present.get_uniform()
  }

  /// Returns the settings the frames are drawn with, as resolved from `options` and smoothed by `antialiasing`; each
  /// unit and stage fills in its own part.
  fn describe_applied(&self, options: &RenderViewOptions, antialiasing: RenderAntialiasing) -> RenderAppliedReport {
    let features: &SceneFeatures = &self.features;
    let mut applied: RenderAppliedReport = RenderAppliedReport {
      antialiasing,
      is_ray_reconstructed: self.shared.resolve.is_ray_reconstructed,
      is_water: options.features.water.is_enabled,
      lighting: None,
      ..RenderAppliedReport::default()
    };

    features.resolve.describe(&mut applied);
    features.shadows.describe(&mut applied, &self.shared.shadow_settings);
    features.reflections.describe(&mut applied);
    features.sky.describe(&mut applied);
    features.bloom.describe(&mut applied);
    features.lights.describe(&mut applied);
    features.grass.describe(&mut applied, &options.features.grass);
    self.stages.lighting.describe(&mut applied);
    self
      .stages
      .effects
      .describe(&mut applied, features.sky.get_sun_sprite().is_some());

    applied
  }

  /// Returns the static draws' pools and the kept and hidden counts of the latest counted cull.
  fn take_static_report(&mut self, scene: &LevelScene) -> RenderStaticReport {
    let [kept_clusters, kept_triangles, occluded_clusters, occluded_triangles] = self.features.statics.take_stats();
    let pools: RenderStaticReport = scene.statics.get_pools();
    let phases: u32 = if self.features.statics.get_cull().is_occluding != 0 {
      2
    } else {
      1
    };

    RenderStaticReport {
      surface_list: RenderPoolUse {
        used: kept_clusters,
        ..pools.surface_list
      },
      commands: StaticBatch::list_deferred().count() as u32 * phases
        + u32::from(self.features.statics.get_cull().is_impostors != 0),
      kept_clusters,
      kept_triangles,
      occluded_clusters,
      occluded_triangles,
      ..pools
    }
  }
}
