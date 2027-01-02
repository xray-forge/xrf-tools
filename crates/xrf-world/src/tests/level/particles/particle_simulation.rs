//! A level's particles: how often an effect moves, and what the renderer is given to draw.

use std::time::Duration;

use xray_particles::ParticleEffect;
use xrf_engine_target::XrayEngine;
use xrf_job::parallel::ThreadPool;
use xrf_job::testing::create_test_pool;
use xrf_math::glam::{Mat4, Vec3, camera};
use xrf_renderer_contract::{CameraFrustum, CameraView, RenderParticleStats, RenderParticleStep, RenderParticles};
use xrf_renderer_core::ProxyHandle;
use xrf_visual::EngineSpace;

use crate::level::particles::particle_emitter::ParticleEmitter;
use crate::level::particles::particle_simulation::ParticleSimulation;
use crate::level::particles::particle_stop::ParticleStop;
use crate::level::particles::placed_effect::PlacedEffect;
use crate::tests::level::particles::fixtures::{SOURCE, flame, simulate, still};

const EFFECT: &str = "flame";

// Metres from the eye at which the scheduler moves the effect every 277 ms.
const DISTANCE: f32 = 100.0;

const START: Duration = Duration::from_secs(1);

fn look_along(look: Vec3) -> CameraFrustum {
  CameraView::new(
    Vec3::ZERO,
    camera::rh::view::look_to_mat4(Vec3::ZERO, look, Vec3::Y),
    60.0,
    1.0,
    0.1,
    1_000.0,
  )
  .get_frustum()
}

fn play(effect: ParticleEffect, is_first_person: bool) -> (ParticleSimulation, ProxyHandle<ParticleEmitter>) {
  let name: String = effect.name.clone();
  let mut simulation: ParticleSimulation = simulate(XrayEngine::Vanilla, vec![effect]);
  let emitter: ProxyHandle<ParticleEmitter> =
    simulation.add_emitter(Mat4::from_translation(Vec3::X * DISTANCE), 1, is_first_person);

  simulation.play(emitter, PlacedEffect::Idle, &name, START);

  (simulation, emitter)
}

fn step(
  simulation: &mut ParticleSimulation,
  time: Duration,
  frustums: &[CameraFrustum],
) -> (RenderParticles, RenderParticleStats) {
  let mut particles: RenderParticles = RenderParticles::default();
  let stats: RenderParticleStats = simulation.simulate(
    &RenderParticleStep {
      time,
      eye: Vec3::ZERO,
      frustums,
      is_parallel: false,
    },
    &mut particles,
  );

  (particles, stats)
}

fn count_moved_frames(frustums: &[CameraFrustum], is_first_person: bool) -> u32 {
  let (mut simulation, _) = play(flame(EFFECT), is_first_person);
  let mut time: Duration = START;

  // Two steps the scheduler makes wherever the effect is seen from: the first gives it a place, the second spaces the
  // next by it.
  for _ in 0..2 {
    time += Duration::from_secs(1);
    step(&mut simulation, time, frustums);
  }

  (0..20)
    .map(|_| {
      time += Duration::from_millis(16);

      step(&mut simulation, time, frustums).1.simulated
    })
    .sum()
}

// Whatever any view draws moves every frame; the rest is left to the scheduler, spaced by the distance from the eye.
#[test]
fn moves_an_effect_every_frame_where_any_view_sees_it() {
  let (towards, away, aside): (CameraFrustum, CameraFrustum, CameraFrustum) =
    (look_along(Vec3::X), look_along(-Vec3::X), look_along(Vec3::Z));

  assert_eq!(count_moved_frames(&[towards], false), 20, "one view seeing it");
  assert_eq!(count_moved_frames(&[away], false), 1, "one view not seeing it");
  assert_eq!(count_moved_frames(&[away, towards], false), 20, "the second view alone");
  assert_eq!(count_moved_frames(&[away, aside], false), 1, "neither view");
  assert_eq!(
    count_moved_frames(&[away], true),
    20,
    "a first-person one, which no view's frustum is asked of"
  );
}

#[test]
fn shows_an_effect_only_where_a_view_sees_it_and_a_first_person_one_always() {
  let (towards, away): (CameraFrustum, CameraFrustum) = (look_along(Vec3::X), look_along(-Vec3::X));
  let count_shown = |effect: ParticleEffect, frustum: CameraFrustum, is_first_person: bool| -> usize {
    let (mut simulation, _) = play(effect, is_first_person);
    let (shown, stats) = step(&mut simulation, START * 2, &[frustum]);

    assert_eq!(stats.effects, 1, "it plays, seen or not");
    assert_eq!(shown.effects.len(), shown.particles.len(), "one particle an effect");

    shown.effects.len()
  };

  assert_eq!(count_shown(flame(EFFECT), towards, false), 1, "the world's seen");
  assert_eq!(count_shown(flame(EFFECT), away, false), 0, "the world's unseen");
  assert_eq!(count_shown(flame(EFFECT), away, true), 1, "first-person");
  assert_eq!(count_shown(still(EFFECT), towards, false), 0, "without a particle");
  assert_eq!(
    count_shown(
      ParticleEffect {
        sprite: None,
        ..flame(EFFECT)
      },
      towards,
      false
    ),
    0,
    "without a sprite"
  );
}

#[test]
fn gives_particles_in_the_space_of_the_renderer() {
  let (mut simulation, emitter) = play(flame(EFFECT), false);
  let velocity: Vec3 = Vec3::new(1.0, 2.0, 3.0);

  simulation.move_emitter(emitter, Mat4::from_translation(Vec3::X * DISTANCE), velocity);

  let (shown, _) = step(&mut simulation, START * 2, &[look_along(Vec3::X)]);
  let place: Vec3 = Vec3::X * DISTANCE + Vec3::from(SOURCE) + velocity * 0.033;

  assert_eq!(shown.particles[0].velocity, EngineSpace::mirror(velocity));
  assert!(
    shown.particles[0]
      .position
      .abs_diff_eq(EngineSpace::mirror(place), 1e-3),
    "{shown:?}"
  );
  assert!(
    shown.effects[0]
      .sphere
      .truncate()
      .abs_diff_eq(shown.particles[0].position, 1e-3),
    "{shown:?}"
  );
}

#[test]
fn carries_one_effect_of_an_emitter_alone() {
  let (mut simulation, emitter) = play(flame(EFFECT), false);

  simulation.play(emitter, PlacedEffect::Enabling, EFFECT, START);
  simulation.carry(emitter, PlacedEffect::Disabled, Vec3::Z);
  simulation.carry(emitter, PlacedEffect::Idle, Vec3::X);

  let (shown, _) = step(&mut simulation, START * 2, &[look_along(Vec3::X)]);
  let velocities: Vec<Vec3> = shown.particles.iter().map(|particle| particle.velocity).collect();

  assert_eq!(velocities, [Vec3::X, Vec3::ZERO], "idle, then enabling");
}

#[test]
fn plays_an_effect_once_until_it_is_stopped() {
  let (mut simulation, emitter) = play(flame(EFFECT), false);
  let count_playing = |simulation: &mut ParticleSimulation, time: Duration| -> u32 {
    step(simulation, time, &[look_along(Vec3::X)]).1.effects
  };

  simulation.play(emitter, PlacedEffect::Idle, EFFECT, START);
  assert_eq!(count_playing(&mut simulation, START * 2), 1, "asked twice");

  simulation.play(emitter, PlacedEffect::Enabling, EFFECT, START * 2);
  assert_eq!(count_playing(&mut simulation, START * 3), 2, "in two slots");

  simulation.stop(emitter, PlacedEffect::Enabling, ParticleStop::AtOnce);
  assert_eq!(
    count_playing(&mut simulation, START * 3),
    1,
    "stopped with its particles"
  );
  assert!(!simulation.is_finished(emitter));

  // Its particles live out first, and it is then finished until it is stopped for good.
  simulation.stop(emitter, PlacedEffect::Idle, ParticleStop::Deferred);
  assert_eq!(count_playing(&mut simulation, START * 3), 1, "dying out");
  assert_eq!(count_playing(&mut simulation, START * 4), 0, "died out");
  assert!(simulation.is_finished(emitter));

  simulation.play(emitter, PlacedEffect::Idle, EFFECT, START * 4);
  assert_eq!(count_playing(&mut simulation, START * 5), 0, "its slot is still taken");

  simulation.stop(emitter, PlacedEffect::Idle, ParticleStop::AtOnce);
  simulation.play(emitter, PlacedEffect::Idle, EFFECT, START * 5);
  assert_eq!(count_playing(&mut simulation, START * 6), 1, "played anew");

  simulation.remove_emitter(emitter);
  assert_eq!(count_playing(&mut simulation, START * 7), 0, "removed");
}

#[test]
fn moves_as_many_effects_over_the_pool_as_alone() {
  let pool: ThreadPool = create_test_pool(2);
  let run = |is_parallel: bool| -> (RenderParticles, RenderParticleStats) {
    let mut simulation: ParticleSimulation = simulate(XrayEngine::Vanilla, vec![flame(EFFECT)]);
    let mut shown: RenderParticles = RenderParticles::default();

    for seed in 0..64 {
      let emitter: ProxyHandle<ParticleEmitter> = simulation.add_emitter(
        Mat4::from_translation(Vec3::new(50.0 + seed as f32, 0.0, 0.0)),
        seed,
        false,
      );

      simulation.play(emitter, PlacedEffect::Idle, EFFECT, START);
    }

    let stats: RenderParticleStats = pool.install(|| {
      simulation.simulate(
        &RenderParticleStep {
          time: START * 2,
          eye: Vec3::ZERO,
          frustums: &[look_along(Vec3::X)],
          is_parallel,
        },
        &mut shown,
      )
    });

    (shown, stats)
  };
  let (shown, stats) = run(false);

  assert_eq!((shown.effects.len(), stats.simulated), (64, 64));
  assert_eq!((shown, stats), run(true));
}
