use std::sync::Arc;
use std::time::Duration;

use xrf_collections::HashMap;
use xrf_job::parallel::ThreadPool;
use xrf_job::testing::create_test_pool;
use xrf_math::Vector3d;
use xrf_math::glam::{Mat4, Vec3, camera};
use xrf_particles::{
  ParticleAction, ParticleActionSource, ParticleActionType, ParticleDomain, ParticleDomainBasis, ParticleDomainPoints,
  ParticleEffect, ParticleEngineProfile, ParticleLibrary, ParticlesEffectsChunk, ParticlesFile, ParticlesGroupsChunk,
  ParticlesHeaderChunk,
};
use xrf_renderer_contract::{
  CameraView, EngineSpace, PlacedEffect, RenderAssetSource, RenderEmitter, RenderParticleDefinitions, RenderViewOptions,
};
use xrf_renderer_core::ProxyAllocator;

use crate::scene::level::particles::level_particles::LevelParticles;
use crate::scene::texture::texture_cache::TextureCache;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_source::EmptySource;
use crate::tests::support::test_workers::create_workers;

const EFFECT: &str = "smoke";

/// How far from the eye the effect plays, where the scheduler steps it every 277 ms.
const DISTANCE: f32 = 100.0;

/// A view from the origin along `look`.
fn look_along(look: Vec3) -> CameraView {
  CameraView::new(
    Vec3::ZERO,
    camera::rh::view::look_to_mat4(Vec3::ZERO, look, Vec3::Y),
    60.0,
    1.0,
    0.1,
    1_000.0,
  )
}

/// A point domain, which is always its one place.
fn stay_at(place: Vector3d) -> ParticleDomain {
  let zero: Vector3d = Vector3d::new(0.0, 0.0, 0.0);

  ParticleDomain {
    domain_type: 0,
    coordinates: ParticleDomainPoints { p1: place, p2: zero },
    basis: ParticleDomainBasis { u: zero, v: zero },
    radius1: 0.0,
    radius2: 0.0,
    radius1_sqr: 0.0,
    radius2_sqr: 0.0,
  }
}

/// A source emitting still particles a metre wide where its emitter stands.
fn emit() -> ParticleAction {
  let (zero, one): (Vector3d, Vector3d) = (Vector3d::new(0.0, 0.0, 0.0), Vector3d::new(1.0, 1.0, 1.0));

  ParticleAction::Source(Box::new(ParticleActionSource {
    action_flags: 0,
    action_type: ParticleActionType::Source,
    position: stay_at(zero),
    velocity: stay_at(zero),
    rot: stay_at(zero),
    size: stay_at(one),
    color: stay_at(one),
    alpha: 1.0,
    particle_rate: 1_000.0,
    age: 0.0,
    age_sigma: 0.0,
    parent_vel: zero,
    parent_motion: 0.0,
  }))
}

/// Frames of 16 ms over 320 ms that step an effect playing ahead of `+x` while `views` are
/// drawn, the first standing for the actor; none where the machine has no GPU.
fn count_stepped_frames(views: &[CameraView]) -> Option<u32> {
  let context = create_test_context("to hold a level's particle surfaces on")?;
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut particles: LevelParticles = LevelParticles::new(&context.device);
  let pool: ThreadPool = create_test_pool(2);
  let options: RenderViewOptions = RenderViewOptions::default();
  let mut time: Duration = Duration::from_secs(1);
  let step = |particles: &mut LevelParticles, time: Duration| -> u32 {
    let frustums = views.iter().map(CameraView::get_frustum).collect();

    particles.start_simulation(&views[0], frustums, &options, time, &pool);

    particles.take_report(0, true).simulated
  };

  particles.add_definitions(
    &context.device,
    &mut textures,
    &source,
    RenderParticleDefinitions {
      library: Arc::new(ParticleLibrary::from(ParticlesFile {
        header: ParticlesHeaderChunk { version: 1 },
        effects: ParticlesEffectsChunk {
          effects: vec![ParticleEffect {
            version: 1,
            name: String::from(EFFECT),
            max_particles: 1,
            actions: vec![emit()],
            flags: 0,
            frame: None,
            sprite: None,
            time_limit: None,
            collision: None,
            velocity_scale: None,
            description: None,
            rotation: None,
            editor_data: None,
          }],
        },
        groups: ParticlesGroupsChunk { groups: Vec::new() },
      })),
      profile: ParticleEngineProfile::default(),
      surfaces: HashMap::default(),
      collider: None,
    },
  );

  let emitter = ProxyAllocator::<RenderEmitter>::new().allocate();

  particles.add_emitter(
    emitter,
    Mat4::from_translation(EngineSpace::mirror(Vec3::X * DISTANCE)),
    1,
  );
  particles.play(emitter, PlacedEffect::Idle, EFFECT, time);

  // Two steps the scheduler is due for wherever the effect is seen from: the first gives it its place to be seen at,
  // the second spaces the next by it.
  for _ in 0..2 {
    time += Duration::from_secs(1);
    step(&mut particles, time);
  }

  Some(
    (0..20)
      .map(|_| {
        time += Duration::from_millis(16);

        step(&mut particles, time)
      })
      .sum(),
  )
}

// The engine's one camera draws what it sees every frame and leaves the rest to its scheduler; with several, whatever
// any of them draws moves every frame, the scheduler still spaced by the actor's distance.
#[test]
fn steps_an_effect_every_frame_where_any_view_sees_it() {
  let (towards, away, aside): (CameraView, CameraView, CameraView) =
    (look_along(Vec3::X), look_along(-Vec3::X), look_along(Vec3::Z));
  let Some(seen) = count_stepped_frames(&[towards]) else {
    return;
  };

  assert_eq!(seen, 20, "one view seeing it");
  assert_eq!(count_stepped_frames(&[away]), Some(1), "one view not seeing it");
  assert_eq!(
    count_stepped_frames(&[away, towards]),
    Some(20),
    "the second view alone"
  );
  assert_eq!(count_stepped_frames(&[away, aside]), Some(1), "neither view");
}
