use std::sync::Arc;
use std::time::Duration;

use xrf_job::parallel::ThreadPool;
use xrf_job::testing::create_test_pool;
use xrf_material::{MaterialBlend, ParticleMaterial};
use xrf_math::glam::{Vec2, Vec3, Vec4, camera};
use xrf_renderer_contract::{
  CameraView, RenderAssetSource, RenderParticle, RenderParticleAlignment, RenderParticleEffect,
  RenderParticleSimulation, RenderParticleSprite, RenderParticleStats, RenderParticleStep, RenderParticles,
  RenderSceneParticles, RenderViewOptions,
};
use xrf_renderer_scene::fixtures::test_context::create_test_context;
use xrf_renderer_scene::fixtures::test_source::EmptySource;
use xrf_renderer_scene::fixtures::test_workers::create_workers;
use xrf_renderer_scene::{SceneParticles, TextureCache};

use crate::feature::effects::particles::particles_view::ParticlesView;
use crate::pass::view::first_person_lens::FirstPersonLens;

struct TestSimulation {
  is_first_person: bool,
}

impl RenderParticleSimulation for TestSimulation {
  fn simulate(&self, _step: &RenderParticleStep<'_>, particles: &mut RenderParticles) -> RenderParticleStats {
    let position: Vec3 = Vec3::X * 100.0;

    particles.effects.push(RenderParticleEffect {
      sprite: 0,
      first: 0,
      count: 1,
      sphere: position.extend(1.0),
      is_first_person: self.is_first_person,
    });
    particles.particles.push(RenderParticle {
      position,
      rotation: 0.0,
      size: Vec2::ONE,
      velocity: Vec3::ZERO,
      color: Vec4::ONE,
      frame: 0,
    });

    RenderParticleStats::default()
  }
}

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

// The first-person lens sees what the camera's frustum may not, so a view with one draws every first-person effect and
// a view without one none. World effects are unaffected.
#[test]
fn fills_first_person_effects_by_the_view_s_lens_and_the_world_s_by_its_frustum() {
  let Some(context) = create_test_context("to hold a level's particle surfaces on") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let pool: ThreadPool = create_test_pool(2);
  let (towards, away): (CameraView, CameraView) = (look_along(Vec3::X), look_along(-Vec3::X));
  let mut count_drawn = |is_first_person: bool, view: &CameraView, lens: Option<f32>| -> u32 {
    let mut particles: SceneParticles = SceneParticles::new(&context.device);
    let mut filled: ParticlesView = ParticlesView::default();

    particles.replace(
      &context.device,
      &mut textures,
      &source,
      RenderSceneParticles {
        simulation: Arc::new(TestSimulation { is_first_person }),
        sprites: vec![RenderParticleSprite {
          material: ParticleMaterial {
            blend: Some(MaterialBlend::Opaque),
            ..ParticleMaterial::default()
          },
          alignment: RenderParticleAlignment::Camera,
          velocity_scale: None,
          sheet: None,
        }],
      },
    );
    particles.start_simulation(Vec3::ZERO, vec![view.get_frustum()], Duration::ZERO, &pool);
    particles.settle();
    filled.fill(
      &particles,
      view,
      FirstPersonLens::of(view, lens),
      &RenderViewOptions::default(),
    );

    filled.get_drawn()
  };

  for lens in [None, Some(40.0)] {
    assert_eq!(count_drawn(false, &towards, lens), 1, "the world's seen, {lens:?}");
    assert_eq!(count_drawn(false, &away, lens), 0, "the world's unseen, {lens:?}");

    for view in [&towards, &away] {
      assert_eq!(
        count_drawn(true, view, lens),
        u32::from(lens.is_some()),
        "first-person, {lens:?}"
      );
    }
  }
}
