use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use wgpu::util::DeviceExt;
use xrf_collections::HashMap;
use xrf_job::parallel::ThreadPool;
use xrf_job::parallel::prelude::*;
use xrf_material::{XraySurfaceDraw, XraySurfaceSampler};
use xrf_math::glam::{Mat4, Vec3};
use xrf_particles::{
  ParticleBounds, ParticleCollider, ParticleEffectInstance, ParticleEngineProfile, ParticleLibrary, ParticleObject,
  ParticleUpdateContext,
};
use xrf_renderer_contract::{
  CameraFrustum, CameraView, EngineSpace, PlacedEffect, RenderAssetSource, RenderEmitter, RenderParticleDefinitions,
  RenderParticlesReport, RenderViewOptions,
};
use xrf_renderer_core::{ProxyHandle, ProxyStore};

use crate::feature::effects::particles::particles_view::ParticlesView;
use crate::pass::view::first_person_lens::FirstPersonLens;
use crate::scene::level::particles::particle_blend::ParticleBlend;
use crate::scene::level::particles::particle_sprite::ParticleSprite;
use crate::scene::level::particles::particle_surface::ParticleSurface;
use crate::scene::level::particles::particle_surface_record::ParticleSurfaceRecord;
use crate::scene::level::particles::placed::particle_emitter_proxy::ParticleEmitterProxy;
use crate::scene::level::particles::placed::particle_stop::ParticleStop;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_role::TextureRole;
use crate::thread::frame_task::FrameTask;

/// The sampler a distorting effect's `l_special` pass binds its distortion map to.
const DISTORTION_SAMPLER: &str = "s_distort";

/// A level's particles: the effects and groups the world read and the emitters it placed, each frame stepped on the
/// workers as the engine schedules them while the frame is prepared, and the effects each view sees filled into its
/// quads far to near for the particle pass (`ParticlesView`), which draws their colour and then their distortion. The
/// world says what plays where; this simulates it, and each view draws it.
pub(crate) struct LevelParticles {
  systems: Option<LevelSystems>,
  /// Empty while a step holds them: whatever reads or changes them settles the step first.
  emitters: ProxyStore<ParticleEmitterProxy, RenderEmitter>,
  /// The step offered to the workers, which answers the emitters it took.
  step: Option<FrameTask<ParticleStep>>,
  /// The effects that stopped playing this frame, told back to the world.
  finished: Vec<(ProxyHandle<RenderEmitter>, PlacedEffect)>,
  /// Each surface's record, which every view's particle pass reads.
  surface_buffer: wgpu::Buffer,
  report: ParticlesTally,
}

/// What the effects are made from, and how each draws.
struct LevelSystems {
  library: Arc<ParticleLibrary>,
  profile: ParticleEngineProfile,
  collider: Option<Arc<dyn ParticleCollider>>,
  surfaces: Vec<ParticleSurface>,
  /// Each effect definition's surface, by the definition's address.
  surface_of: HashMap<usize, u32>,
  texture_slots: BTreeSet<u32>,
}

/// A step's outcome: the emitters it stepped, the effects that stopped, what they came to and what it took.
struct ParticleStep {
  emitters: ProxyStore<ParticleEmitterProxy, RenderEmitter>,
  finished: Vec<(ProxyHandle<RenderEmitter>, PlacedEffect)>,
  report: RenderParticlesReport,
  time: f32,
}

/// One effect a view draws: how far from its eye, its surface by index and record, and the sprites its quads are
/// filled by.
struct DrawnEffect<'a> {
  distance_squared: f32,
  effect: &'a ParticleEffectInstance,
  surface: u32,
  drawing: &'a ParticleSurface,
  sprite: &'a ParticleSprite,
}

/// What the frames since the last report came to.
#[derive(Default)]
struct ParticlesTally {
  last: RenderParticlesReport,
  simulation_time: f32,
  frames: u32,
}

impl LevelParticles {
  /// Objects a worker steps at least: fewer would cost more waking it than it saves.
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

  /// Takes what the effects are made from, asking for every sprite's textures.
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
          textures.request(reference, role, source, &mut texture_slots)
        })
      };

      surface_of.insert(Arc::as_ptr(effect) as usize, surfaces.len() as u32);
      surfaces.push(ParticleSurface {
        record: ParticleSurfaceRecord {
          texture: request(texture, TextureRole::get_diffuse(blend == Some(ParticleBlend::CutOut))),
          flags: if descriptor.is_texture_clamped {
            ParticleSurfaceRecord::IS_CLAMPED
          } else {
            0
          },
          // Every forward particle pass tests against zero; `SET` against its own reference.
          alpha_reference: match descriptor.draw {
            XraySurfaceDraw::AlphaTested { reference } => f32::from(reference) / 255.0,
            _ => 0.0,
          },
          // As the water's own distortion map, neutral at mid grey while it loads.
          distortion: request(distortion, TextureRole::Distortion),
        },
        is_distorting: distortion.is_some(),
        blend,
      });
    }

    log::info!("Native viewport particles {} effect surfaces", surfaces.len());

    let mut records: Vec<ParticleSurfaceRecord> = surfaces.iter().map(|surface| surface.record).collect();

    // A binding cannot be empty: no surface is bound as one.
    if records.is_empty() {
      records.push(ParticleSurfaceRecord::default());
    }

    self.surface_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
      label: Some("particle surfaces"),
      contents: bytemuck::cast_slice(&records),
      usage: wgpu::BufferUsages::STORAGE,
    });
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

  /// Takes an emitter out with whatever plays at it.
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

  /// Moves an emitter and every effect playing at it, their sources taking on its velocity.
  pub(crate) fn move_emitter(&mut self, handle: ProxyHandle<RenderEmitter>, transform: Mat4, velocity: Vec3) {
    self.settle();

    if let Some(emitter) = self.emitters.get_mut(handle) {
      emitter.transform = transform;
      emitter.objects.move_to(&transform, velocity);
    }
  }

  /// Moves one effect's sources at a velocity where its emitter stands.
  pub(crate) fn carry(&mut self, handle: ProxyHandle<RenderEmitter>, effect: PlacedEffect, velocity: Vec3) {
    self.settle();

    if let Some(emitter) = self.emitters.get_mut(handle) {
      emitter.objects.carry(effect, &emitter.transform, velocity);
    }
  }

  /// The effects that stopped playing since the last call, for the world.
  pub(crate) fn take_finished(&mut self) -> Vec<(ProxyHandle<RenderEmitter>, PlacedEffect)> {
    self.settle();

    std::mem::take(&mut self.finished)
  }

  /// Starts stepping every playing effect on the frame's `pool` to engine time `time`: every frame one any of
  /// `frustums` reaches, as it is drawn, and else as often as the engine's scheduler would by its distance from the
  /// `actor`'s eye. A first-person one moves every frame, no frustum being the first-person lens's.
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
      // Most objects are neither in view nor due for the scheduler: only the rest are stepped, a few to a worker.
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
      // A step the frame took back for want of a free worker runs on the render thread, outside the pool.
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

  /// Joins the step offered to the workers, if one was, and takes back its emitters and what stopped: before any view
  /// fills its quads from them.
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

  /// Fills a view's quads with the effects in its camera, far to near, once the frame's step is in (`settle`); none
  /// while particles are not drawn in it. A first-person effect is filled whole where the view has a `first_person`
  /// lens, which may see what its camera's frustum does not, and left out where it has none.
  pub(crate) fn fill(
    &self,
    view: &CameraView,
    first_person: Option<FirstPersonLens>,
    options: &RenderViewOptions,
    into: &mut ParticlesView,
  ) {
    into.clear();

    let Some(level) = self.systems.as_ref() else {
      return;
    };

    if !options.show.is_particled || !options.mode.is_lit {
      return;
    }

    let eye: Vec3 = EngineSpace::mirror(view.position);
    let frustum: CameraFrustum = view.get_frustum();
    let world_sprite: ParticleSprite = ParticleSprite::new(view);
    let first_person_sprite: Option<ParticleSprite> =
      first_person.map(|lens| ParticleSprite::new_first_person(view, lens));
    let mut drawn: Vec<DrawnEffect<'_>> = Vec::new();

    for (is_first_person, effect) in self.emitters.as_slice().iter().flat_map(|emitter| {
      emitter
        .objects
        .iter()
        .flat_map(|object| object.get_instance().get_effects())
        .map(move |effect| (emitter.is_first_person, effect))
    }) {
      let sprite: &ParticleSprite = match (is_first_person, &first_person_sprite) {
        (false, _) => &world_sprite,
        (true, Some(sprite)) => sprite,
        (true, None) => continue,
      };
      let Some(&surface) = level
        .surface_of
        .get(&(std::ptr::from_ref(effect.get_definition()) as usize))
      else {
        continue;
      };
      let drawing: &ParticleSurface = &level.surfaces[surface as usize];
      let is_drawing: bool = drawing.blend.is_some() || drawing.is_distorting;

      if is_drawing
        && !effect.get_pool().is_empty()
        && (is_first_person || Self::is_in_view(&frustum, effect.get_bounds()))
      {
        let (center, _) = effect.get_bounds().get_sphere();

        drawn.push(DrawnEffect {
          distance_squared: center.distance_squared(eye),
          effect,
          surface,
          drawing,
          sprite,
        });
      }
    }

    // Far to near, as `mapSorted` draws what blends and `mapDistort` what distorts; every effect is sorted, as nothing
    // else orders them.
    drawn.sort_by(|a, b| b.distance_squared.total_cmp(&a.distance_squared));

    for DrawnEffect {
      effect,
      surface,
      drawing,
      sprite,
      ..
    } in drawn
    {
      into.push_effect(sprite, effect, surface, drawing);
    }
  }

  /// Every surface's record, which each view's particle pass reads.
  pub(crate) fn get_surfaces(&self) -> &wgpu::Buffer {
    &self.surface_buffer
  }

  /// The texture slots the sprites sample.
  pub(crate) fn list_texture_slots(&self) -> impl Iterator<Item = u32> + '_ {
    self
      .systems
      .iter()
      .flat_map(|systems| systems.texture_slots.iter().copied())
  }

  /// What the last frame's simulation came to, with its mean cost since the driving view last reported; `drawn` is what
  /// a view drew of it. Only the driving view's report starts the mean again, so another view reporting in the same
  /// round reads the same mean rather than none.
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

  /// Whether bounds in engine space stand within a frustum in renderer space.
  fn is_in_view(frustum: &CameraFrustum, bounds: ParticleBounds) -> bool {
    let (center, radius) = bounds.get_sphere();

    frustum.reaches(EngineSpace::mirror(center).extend(radius))
  }
}
