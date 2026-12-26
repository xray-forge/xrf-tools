use crate::ray::ray_scene::RayScene;
use crate::ray::ray_tracing::RayTracing;

/// Ray scene and backend the cover pass traces with.
#[derive(Clone, Copy)]
pub(crate) struct AiCoverTracing<'a> {
  pub(crate) scene: RayScene<'a>,
  pub(crate) tracing: &'a RayTracing,
}
