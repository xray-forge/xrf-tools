use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::BTreeSet;
use xrf_job::parallel::ThreadPool;
use xrf_material::{MaterialBlend, ParticleMaterial};
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{
  CameraFrustum, RenderAssetSource, RenderParticleSimulation, RenderParticleSprite, RenderParticleStats,
  RenderParticleStep, RenderParticles, RenderParticlesReport, RenderSceneParticles,
};
use xrf_renderer_core::BufferInit;

use crate::frame::frame_task::FrameTask;
use crate::scene::level::particles::particle_blend::ParticleBlend;
use crate::scene::level::particles::particle_effect_draw::ParticleEffectDraw;
use crate::scene::level::particles::particle_surface::ParticleSurface;
use crate::scene::level::particles::particle_surface_record::ParticleSurfaceRecord;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_role::TextureRole;

/// Particles of a level: the application's simulation, what its effects draw with, and the particles of this frame.
///
/// The simulation is stepped on the workers each frame. Each view then fills quads for the effects it sees, far to near
/// (`ParticlesView`).
pub struct SceneParticles {
  systems: Option<SceneSystems>,
  /// Particles of this frame; empty while a step holds them, and while no view draws any.
  seen: RenderParticles,
  /// Step running on the workers, which returns the particles it took.
  step: Option<FrameTask<ParticleStep>>,
  /// Records of the surfaces, read by every view's particle pass.
  surface_buffer: wgpu::Buffer,
  report: ParticlesTally,
}

/// Simulation of the level's particles, and how the sprites of its effects draw.
struct SceneSystems {
  simulation: Arc<dyn RenderParticleSimulation>,
  sprites: Vec<RenderParticleSprite>,
  /// Surface of each sprite.
  surfaces: Vec<ParticleSurface>,
  texture_slots: BTreeSet<u32>,
}

/// Result of a step: the particles the views may see, its counts and its duration.
struct ParticleStep {
  seen: RenderParticles,
  stats: RenderParticleStats,
  time: f32,
}

/// Totals of the frames since the last report.
#[derive(Default)]
struct ParticlesTally {
  last: RenderParticleStats,
  simulation_time: f32,
  frames: u32,
}

impl SceneParticles {
  pub fn new(device: &wgpu::Device) -> Self {
    Self {
      systems: None,
      seen: RenderParticles::default(),
      step: None,
      surface_buffer: device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("particle surfaces"),
        size: size_of::<ParticleSurfaceRecord>() as u64,
        usage: wgpu::BufferUsages::STORAGE,
        mapped_at_creation: false,
      }),
      report: ParticlesTally::default(),
    }
  }

  /// Takes the level's particles in place of those before, and requests the textures of every sprite.
  pub fn replace(
    &mut self,
    device: &wgpu::Device,
    textures: &mut TextureCache,
    source: &Arc<dyn RenderAssetSource>,
    RenderSceneParticles { simulation, sprites }: RenderSceneParticles,
  ) {
    self.settle();
    self.seen.clear();

    let mut texture_slots: BTreeSet<u32> = BTreeSet::new();
    let surfaces: Vec<ParticleSurface> = sprites
      .iter()
      .map(|sprite| Self::read_surface(&sprite.material, textures, source, &mut texture_slots))
      .collect();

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
    self.systems = Some(SceneSystems {
      simulation,
      sprites,
      surfaces,
      texture_slots,
    });
  }

  /// Returns how a sprite of `material` draws, requesting its textures and noting their slots in `texture_slots`.
  fn read_surface(
    material: &ParticleMaterial,
    textures: &mut TextureCache,
    source: &Arc<dyn RenderAssetSource>,
    texture_slots: &mut BTreeSet<u32>,
  ) -> ParticleSurface {
    let mut request = |reference: &Option<String>, role: TextureRole| {
      reference.as_deref().map_or(0, |reference| {
        textures.request_atlas(reference, role, source, texture_slots)
      })
    };

    ParticleSurface {
      record: ParticleSurfaceRecord {
        texture: request(
          &material.base_color_texture,
          TextureRole::get_diffuse(material.blend.unwrap_or_default()),
        ),
        flags: if material.is_clamped {
          ParticleSurfaceRecord::IS_CLAMPED
        } else {
          0
        },
        alpha_reference: match material.blend {
          Some(
            MaterialBlend::Masked { cutoff } | MaterialBlend::Alpha { cutoff } | MaterialBlend::Additive { cutoff, .. },
          ) => cutoff,
          Some(MaterialBlend::Opaque | MaterialBlend::Multiply { .. }) | None => 0.0,
        },
        // Neutral at mid grey while it loads, like the water's distortion map.
        distortion: request(&material.distortion_texture, TextureRole::Distortion),
      },
      is_distorting: material.distortion_texture.is_some(),
      blend: material.blend.map(ParticleBlend::from),
    }
  }

  /// Starts moving the particles to `time` on `pool`, for the views with `frustums` and the scene's driving `eye`.
  ///
  /// Nothing moves and nothing is drawn while `frustums` is empty, as no view then draws particles.
  pub fn start_simulation(&mut self, eye: Vec3, frustums: Vec<CameraFrustum>, time: Duration, pool: &ThreadPool) {
    self.settle();
    self.seen.clear();

    let Some(systems) = self.systems.as_ref() else {
      return;
    };

    if frustums.is_empty() {
      self.report.last = RenderParticleStats::default();

      return;
    }

    let simulation: Arc<dyn RenderParticleSimulation> = Arc::clone(&systems.simulation);
    let mut seen: RenderParticles = std::mem::take(&mut self.seen);

    // A step no worker was free for runs on the render thread, outside the pool.
    let step = move |is_parallel: bool| {
      xrf_profiler::scope!("particles");

      let started: Instant = Instant::now();
      let stats: RenderParticleStats = simulation.simulate(
        &RenderParticleStep {
          time,
          eye,
          frustums: &frustums,
          is_parallel,
        },
        &mut seen,
      );

      ParticleStep {
        seen,
        stats,
        time: started.elapsed().as_secs_f32() * 1000.0,
      }
    };

    self.step = Some(FrameTask::start(pool, step));
  }

  /// Joins the running step and takes its particles, before any view fills its quads.
  pub fn settle(&mut self) {
    let Some(step) = self.step.take() else {
      return;
    };

    xrf_profiler::scope!("particles wait");

    let Some(ParticleStep { seen, stats, time }) = step.join() else {
      log::error!("A particle step ended without answering; this frame draws no particles");

      return;
    };

    self.seen = seen;
    self.report.last = stats;
    self.report.simulation_time += time;
    self.report.frames += 1;
  }

  /// Returns every effect that a view may see this frame, with how it draws, after `settle`.
  ///
  /// An effect whose sprite the level does not have is left out.
  pub fn list_effects(&self) -> impl Iterator<Item = ParticleEffectDraw<'_>> {
    debug_assert!(self.step.is_none(), "a running step holds the particles");

    self.systems.iter().flat_map(|systems| {
      self.seen.effects.iter().filter_map(|effect| {
        Some(ParticleEffectDraw {
          particles: self.seen.get_particles(effect),
          sprite: systems.sprites.get(effect.sprite as usize)?,
          surface: systems.surfaces.get(effect.sprite as usize)?,
          surface_index: effect.sprite,
          sphere: effect.sphere,
          is_first_person: effect.is_first_person,
        })
      })
    })
  }

  /// Returns the records of the surfaces, read by each view's particle pass.
  pub fn get_surfaces(&self) -> &wgpu::Buffer {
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
  pub fn take_report(&mut self, drawn: u32, is_driving: bool) -> RenderParticlesReport {
    self.settle();

    let RenderParticleStats {
      effects,
      particles,
      simulated,
    } = self.report.last;
    let report: RenderParticlesReport = RenderParticlesReport {
      effects,
      particles,
      simulated,
      drawn,
      simulation_time: self.report.simulation_time / self.report.frames.max(1) as f32,
    };

    if is_driving {
      self.report.simulation_time = 0.0;
      self.report.frames = 0;
    }

    report
  }
}
