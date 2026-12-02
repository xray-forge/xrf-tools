use std::sync::Arc;

use xrf_geometry::{BvhTracer, Ray, TraceHit, Tracer};
use xrf_math::glam::Vec3;
use xrf_particles::{ParticleCollider, ParticleContact};

/// Level collision form for colliding particle effects: `CObjectSpace::RayPick` over the static form, in engine space.
pub struct LevelParticleCollider {
  tracer: Arc<BvhTracer>,
}

impl LevelParticleCollider {
  /// Creates a collider over the form `tracer` traces.
  pub(crate) fn new(tracer: Arc<BvhTracer>) -> Self {
    Self { tracer }
  }
}

impl ParticleCollider for LevelParticleCollider {
  fn pick(&self, origin: Vec3, direction: Vec3, range: f32, _is_dynamic: bool) -> Option<ParticleContact> {
    // todo: Collide `dfCollisionDyn` effects with spawned objects too (`rqtBoth`); the level's form alone answers.
    let hit: TraceHit = self.tracer.get_nearest_hit(&Ray::new(origin, direction, range))?;

    Some(ParticleContact {
      distance: hit.distance,
      normal: self.tracer.get_triangle(hit.face).get_normal(),
    })
  }
}
