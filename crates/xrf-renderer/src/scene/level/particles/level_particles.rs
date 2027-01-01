use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::{BTreeSet, HashMap};
use xrf_job::parallel::ThreadPool;
use xrf_job::parallel::prelude::*;
use xrf_material::{XraySurfaceDraw, XraySurfaceSampler};
use xrf_math::glam::{Mat4, Vec3};
use xrf_particles::{
  ParticleBounds, ParticleCollider, ParticleEngineProfile, ParticleLibrary, ParticleObject, ParticleUpdateContext,
};
use xrf_renderer_contract::{
  CameraFrustum, CameraView, EngineSpace, PlacedEffect, RenderAssetSource, RenderEmitter, RenderParticleDefinitions,
  RenderParticlesReport, RenderViewOptions,
};
use xrf_renderer_core::{BufferInit, ProxyHandle, ProxyStore};

use crate::frame::frame_task::FrameTask;
use crate::scene::level::particles::particle_blend::ParticleBlend;
use crate::scene::level::particles::particle_effect_draw::ParticleEffectDraw;
use crate::scene::level::particles::particle_surface::ParticleSurface;
use crate::scene::level::particles::particle_surface_record::ParticleSurfaceRecord;
use crate::scene::level::particles::placed::particle_emitter_proxy::ParticleEmitterProxy;
use crate::scene::level::particles::placed::particle_stop::ParticleStop;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_role::TextureRole;

/// Sampler name of the distortion map in an effect's `l_special` pass.
const DISTORTION_SAMPLER: &str = "s_distort";

/// Particles of a level: effect and group definitions, and the emitters the world placed.
///
/// Playing effects are stepped on the workers each frame, on the engine's schedule. Each view then fills quads for the
/// effects it sees, far to near (`ParticlesView`). The world decides what plays where.
pub(crate) struct LevelParticles {
  systems: Option<LevelSystems>,
  /// Empty while a step holds them, so any access settles the step first.
  emitters: ProxyStore<ParticleEmitterProxy, RenderEmitter>,
  /// Step running on the workers, which returns the emitters it took.
  step: Option<FrameTask<ParticleStep>>,
  /// Effects that stopped this frame, for the world's feedback.
  finished: Vec<(ProxyHandle<RenderEmitter>, PlacedEffect)>,
  /// Records of the surfaces, read by every view's particle pass.
  surface_buffer: wgpu::Buffer,
  report: ParticlesTally,
}

/// Effect definitions and how each draws.
struct LevelSystems {
  library: Arc<ParticleLibrary>,
  profile: ParticleEngineProfile,
  collider: Option<Arc<dyn ParticleCollider>>,
  surfaces: Vec<ParticleSurface>,
  /// Surface of each effect definition, by the definition's address.
  surface_of: HashMap<usize, u32>,
  texture_slots: BTreeSet<u32>,
}

/// Result of a step: the emitters it took, the effects that stopped, its counts and its duration.
struct ParticleStep {
  emitters: ProxyStore<ParticleEmitterProxy, RenderEmitter>,
  finished: Vec<(ProxyHandle<RenderEmitter>, PlacedEffect)>,
  report: RenderParticlesReport,
  time: f32,
}

/// Totals of the frames since the last report.
#[derive(Default)]
struct ParticlesTally {
  last: RenderParticlesReport,
  simulation_time: f32,
  frames: u32,
}

impl LevelParticles {
  /// Fewest objects given to one worker; waking it for fewer costs more than it saves.
  const STEPPED_PER_WORKER: usize = 8;

  pub(crate) fn new(device: &wgpu::Device) -> Self {
    Self {
      systems: None,
      emitters: ProxyStore::new(),
      step: None,
      finished: Vec::new(),
      surface_buffer: device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("particle surfaces"),
        size: size_of::<ParticleSurfaceRecord>() as u64,
        usage: wgpu::BufferUsages::STORAGE,
        mapped_at_creation: false,
      }),
      report: ParticlesTally::default(),
    }
  }

  /// Adds the effect definitions and requests the textures of every sprite.
  pub(crate) fn add_definitions(
    &mut self,
    device: &wgpu::Device,
    textures: &mut TextureCache,
    source: &Arc<dyn RenderAssetSource>,
    read: RenderParticleDefinitions,
  ) {
    let mut surfaces: Vec<ParticleSurface> = Vec::with_capacity(read.surfaces.len());
    let mut surface_of: HashMap<usize, u32> = HashMap::with_capacity(read.surfaces.len());
    let mut texture_slots: BTreeSet<u32> = BTreeSet::new();

    for (name, descriptor) in &read.surfaces {
      let Some(effect) = read.library.get_effect(name) else {
        continue;
      };
      let blend: Option<ParticleBlend> = ParticleBlend::of(descriptor.draw);
      let texture: Option<&str> = descriptor
        .textures
        .first()
        .map(String::as_str)
        .filter(|_| blend.is_some());
      let distortion: Option<&str> =
        descriptor.find_sampler(XraySurfaceSampler::DISTORTION_ELEMENT, DISTORTION_SAMPLER);
      let mut request = |reference: Option<&str>, role: TextureRole| {
        reference.map_or(0, |reference| {
          textures.request_atlas(reference, role, source, &mut texture_slots)
        })
      };

      surface_of.insert(Arc::as_ptr(effect) as usize, surfaces.len() as u32);
      surfaces.push(ParticleSurface {
        record: ParticleSurfaceRecord {
          texture: request(
            texture,
            TextureRole::get_diffuse(descriptor.draw.to_blend().unwrap_or_default()),
          ),
          flags: if descriptor.is_texture_clamped {
            ParticleSurfaceRecord::IS_CLAMPED
          } else {
            0
          },
          // Every forward particle pass tests alpha against zero, and `SET` against its own reference.
          alpha_reference: match descriptor.draw {
            XraySurfaceDraw::AlphaTested { reference } => f32::from(reference) / 255.0,
            _ => 0.0,
          },
          // Neutral at mid grey while it loads, like the water's distortion map.
          distortion: request(distortion, TextureRole::Distortion),
        },
        is_distorting: distortion.is_some(),
        blend,
      });
    }

    log::info!("Native viewport particles {} effect surfaces", surfaces.len());

    let mut records: Vec<ParticleSurfaceRecord> = surfaces.iter().map(|surface| surface.record).collect();

    // A binding cannot be empty, so a scene without surfaces binds one record.
    if records.is_empty() {
      records.push(ParticleSurfaceRecord::default());
    }

    self.surface_buffer = BufferInit::create(
      device,
      &wgpu::util::BufferInitDescriptor {
        label: Some("particle surfaces"),
        contents: bytemuck::cast_slice(&records),
        usage: wgpu::BufferUsages::STORAGE,
      },
    );
    self.systems = Some(LevelSystems {
      library: read.library,
      profile: read.profile,
      collider: read.collider,
      surfaces,
      surface_of,
      texture_slots,
    });
  }

  /// Places an emitter at the handle the world allocated.
  pub(crate) fn add_emitter(&mut self, handle: ProxyHandle<RenderEmitter>, emitter: ParticleEmitterProxy) {
    self.settle();
    self.emitters.insert(handle, emitter);
  }

  /// Removes an emitter with everything playing at it.
  pub(crate) fn remove_emitter(&mut self, handle: ProxyHandle<RenderEmitter>) {
    self.settle();
    self.emitters.remove(handle);
  }

  /// Plays an effect at an emitter from engine time `time`, unless it already plays there or no definitions are loaded.
  pub(crate) fn play(&mut self, handle: ProxyHandle<RenderEmitter>, effect: PlacedEffect, name: &str, time: Duration) {
    self.settle();

    let now: u64 = time.as_millis() as u64;
    let (Some(systems), Some(emitter)) = (&self.systems, self.emitters.get_mut(handle)) else {
      return;
    };
    let context: ParticleUpdateContext<'_> = ParticleUpdateContext {
      library: &systems.library,
      profile: &systems.profile,
      collider: systems.collider.as_deref(),
    };

    emitter
      .objects
      .play(effect, name, &emitter.transform, emitter.seed, &context, now);
  }

  /// Stops an effect playing at an emitter, as `stop` asks.
  pub(crate) fn stop(&mut self, handle: ProxyHandle<RenderEmitter>, effect: PlacedEffect, stop: ParticleStop) {
    self.settle();

    if let Some(emitter) = self.emitters.get_mut(handle) {
      emitter.objects.stop(effect, stop);
    }
  }

  /// Moves an emitter and its effects, whose sources take on its velocity.
  pub(crate) fn move_emitter(&mut self, handle: ProxyHandle<RenderEmitter>, transform: Mat4, velocity: Vec3) {
    self.settle();

    if let Some(emitter) = self.emitters.get_mut(handle) {
      emitter.transform = transform;
      emitter.objects.move_to(&transform, velocity);
    }
  }

  /// Gives one effect's sources a velocity, at the emitter's current place.
  pub(crate) fn carry(&mut self, handle: ProxyHandle<RenderEmitter>, effect: PlacedEffect, velocity: Vec3) {
    self.settle();

    if let Some(emitter) = self.emitters.get_mut(handle) {
      emitter.objects.carry(effect, &emitter.transform, velocity);
    }
  }

  /// Takes the effects that stopped playing since the last call, for the world.
  pub(crate) fn take_finished(&mut self) -> Vec<(ProxyHandle<RenderEmitter>, PlacedEffect)> {
    self.settle();

    std::mem::take(&mut self.finished)
  }

  /// Starts stepping every playing effect on `pool` to engine time `time`.
  ///
  /// An effect that any of `frustums` reaches is stepped every frame, others as often as the engine's scheduler would
  /// by their distance from the `actor`'s eye. First-person effects step every frame, since no frustum here is the
  /// first-person lens's.
  ///
  /// Engine time never runs back, unlike the level's clock. Does nothing while particles are not drawn.
  pub(crate) fn start_simulation(
    &mut self,
    actor: &CameraView,
    frustums: Vec<CameraFrustum>,
    options: &RenderViewOptions,
    time: Duration,
    pool: &ThreadPool,
  ) {
    self.settle();

    let Some(level) = self.systems.as_ref() else {
      return;
    };

    if !options.show.is_particled || !options.mode.is_lit {
      self.report.last = RenderParticlesReport::default();

      return;
    }

    let now: u64 = time.as_millis() as u64;
    let eye: Vec3 = EngineSpace::mirror(actor.position);
    let (library, profile, collider) = (Arc::clone(&level.library), level.profile, level.collider.clone());
    let mut emitters: ProxyStore<ParticleEmitterProxy, RenderEmitter> = std::mem::take(&mut self.emitters);

    let step = move |is_parallel: bool| {
      xrf_profiler::scope!("particles");

      let started: Instant = Instant::now();
      let context: ParticleUpdateContext<'_> = ParticleUpdateContext {
        library: &library,
        profile: &profile,
        collider: collider.as_deref(),
      };
      // Most objects are neither in view nor due, so only the rest are split between workers.
      let mut due: Vec<(&mut ParticleObject, bool)> = emitters
        .as_mut_slice()
        .iter_mut()
        .flat_map(|emitter| {
          let is_first_person: bool = emitter.is_first_person;

          emitter.objects.iter_mut().map(move |object| (object, is_first_person))
        })
        .filter_map(|(object, is_first_person)| {
          let bounds: ParticleBounds = object.get_instance().get_bounds();
          let is_in_view: bool = is_first_person || frustums.iter().any(|frustum| Self::is_in_view(frustum, bounds));

          object.is_due(now, is_in_view).then_some((object, is_in_view))
        })
        .collect();
      let advance = |(object, is_in_view): &mut (&mut ParticleObject, bool)| -> u32 {
        u32::from(object.advance(now, eye, *is_in_view, &context))
      };
      // A step no worker was free for runs on the render thread, outside the pool.
      let simulated: u32 = if is_parallel {
        due
          .par_iter_mut()
          .with_min_len(Self::STEPPED_PER_WORKER)
          .map(advance)
          .sum()
      } else {
        due.iter_mut().map(advance).sum()
      };
      let mut finished: Vec<(ProxyHandle<RenderEmitter>, PlacedEffect)> = Vec::new();
      let mut report: RenderParticlesReport = RenderParticlesReport {
        simulated,
        ..RenderParticlesReport::default()
      };

      for (handle, emitter) in emitters.iter_mut() {
        finished.extend(
          emitter
            .objects
            .take_finished()
            .into_iter()
            .map(|effect| (handle, effect)),
        );

        for effect in emitter
          .objects
          .iter()
          .flat_map(|object| object.get_instance().get_effects())
        {
          report.effects += u32::from(effect.is_playing());
          report.particles += effect.get_pool().len() as u32;
        }
      }

      ParticleStep {
        emitters,
        finished,
        report,
        time: started.elapsed().as_secs_f32() * 1000.0,
      }
    };

    self.step = Some(FrameTask::start(pool, step));
  }

  /// Joins the running step and takes back its emitters and stopped effects, before any view fills its quads.
  pub(crate) fn settle(&mut self) {
    let Some(step) = self.step.take() else {
      return;
    };

    xrf_profiler::scope!("particles wait");

    let Some(ParticleStep {
      emitters,
      finished,
      report,
      time,
    }) = step.join()
    else {
      log::error!("A particle step ended without answering; its effects are gone");

      return;
    };

    self.emitters = emitters;
    self.finished.extend(finished);
    self.report.last = report;
    self.report.simulation_time += time;
    self.report.frames += 1;
  }

  /// Returns every placed effect that has a surface, with how it draws, after `settle`.
  pub(crate) fn list_effects(&self) -> impl Iterator<Item = ParticleEffectDraw<'_>> {
    debug_assert!(self.step.is_none(), "a running step holds the emitters");

    self.systems.iter().flat_map(|systems| {
      self.emitters.as_slice().iter().flat_map(|emitter| {
        emitter
          .objects
          .iter()
          .flat_map(|object| object.get_instance().get_effects())
          .filter_map(|effect| {
            let definition: usize = std::ptr::from_ref(effect.get_definition()) as usize;
            let surface_index: u32 = *systems.surface_of.get(&definition)?;

            Some(ParticleEffectDraw {
              effect,
              surface: &systems.surfaces[surface_index as usize],
              surface_index,
              is_first_person: emitter.is_first_person,
            })
          })
      })
    })
  }

  /// Returns the records of the surfaces, read by each view's particle pass.
  pub(crate) fn get_surfaces(&self) -> &wgpu::Buffer {
    &self.surface_buffer
  }

  /// Returns the texture slots the sprites sample.
  pub(crate) fn list_texture_slots(&self) -> impl Iterator<Item = u32> + '_ {
    self
      .systems
      .iter()
      .flat_map(|systems| systems.texture_slots.iter().copied())
  }

  /// Reports the last frame's simulation and its mean cost since the driving view last reported; `drawn` is what the
  /// view drew.
  ///
  /// Only the driving view's report resets the mean, so other views reporting in the same round read the same value.
  pub(crate) fn take_report(&mut self, drawn: u32, is_driving: bool) -> RenderParticlesReport {
    self.settle();

    let report: RenderParticlesReport = RenderParticlesReport {
      simulation_time: self.report.simulation_time / self.report.frames.max(1) as f32,
      drawn,
      ..self.report.last
    };

    if is_driving {
      self.report.simulation_time = 0.0;
      self.report.frames = 0;
    }

    report
  }

  /// Returns whether engine-space bounds are inside a renderer-space frustum.
  pub(crate) fn is_in_view(frustum: &CameraFrustum, bounds: ParticleBounds) -> bool {
    let (center, radius) = bounds.get_sphere();

    frustum.reaches(EngineSpace::mirror(center).extend(radius))
  }
}
