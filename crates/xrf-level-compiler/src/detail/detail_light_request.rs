use xray_level::{LevelDetailsFile, LevelLightsFile};

use crate::ray::ray_scene::RayScene;
use crate::ray::ray_tracing::RayTracing;

/// Input of [`crate::detail::detail_lighter::DetailLighter::light`].
#[derive(Clone, Copy)]
pub struct DetailLightRequest<'a> {
  /// Unlit details the build exported, `build.details`.
  pub details: &'a LevelDetailsFile,
  /// Ray model of `build.cform` (`BuildCformFile::build_tracer`) with its shadow materials.
  pub scene: RayScene<'a>,
  /// Light lists of `build.lights`.
  pub lights: &'a LevelLightsFile,
  /// Tracer of the shadow rays.
  pub tracing: &'a RayTracing,
}
