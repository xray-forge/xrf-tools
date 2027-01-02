use std::sync::{Arc, MutexGuard};
use std::time::Duration;

use xray_spawn::SpawnId;
use xrf_collections::HashMap;
use xrf_math::glam::Mat4;
use xrf_renderer_contract::{
  LevelParts, RenderLevelPart, RenderLevelParticles, RenderLightState, RenderParticleSimulation, RenderPlacedLight,
  RenderSceneUpdate, RenderViewOptions,
};
use xrf_renderer_core::ProxyHandle;
use xrf_streaming::LoadWorkers;

use crate::contract::weather::world_ambient_report::WorldAmbientReport;
use crate::host::particle::world_level_particles::WorldLevelParticles;
use crate::host::particle::world_particle_source::WorldParticleSource;
use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::ambient::ambient_gust::AmbientGust;
use crate::level::ambient::level_ambient_effects::LevelAmbientEffects;
use crate::level::effects::anchor_places::AnchorPlaces;
use crate::level::effects::camera_hemi::CameraHemi;
use crate::level::effects::campfire_frame::CampfireFrame;
use crate::level::effects::campfire_state::CampfireState;
use crate::level::effects::effect_clocks::EffectClocks;
use crate::level::effects::effects_frame::EffectsFrame;
use crate::level::effects::host_effect_player::HostEffectPlayer;
use crate::level::effects::host_effect_systems::HostEffectSystems;
use crate::level::effects::hosted_effects::HostedEffects;
use crate::level::effects::level_campfires::LevelCampfires;
use crate::level::effects::level_object_motions::LevelObjectMotions;
use crate::level::effects::object_motion_pose::ObjectMotionPose;
use crate::level::effects::placed_emitter::PlacedEmitter;
use crate::level::effects::placed_world::PlacedWorld;
use crate::level::effects::zone_fast_modes::ZoneFastModes;
use crate::level::level_update_context::LevelUpdateContext;
use crate::level::lights::level_lights::LevelLights;
use crate::level::lights::light_conditions::LightConditions;
use crate::level::loading::loader_once::LoaderOnce;
use crate::level::particles::particle_emitter::ParticleEmitter;
use crate::level::particles::particle_simulation::ParticleSimulation;
use crate::level::particles::particle_stop::ParticleStop;
use crate::level::particles::placed_effect::PlacedEffect;
use crate::level::particles::shared_particle_simulation::SharedParticleSimulation;
use crate::sound::schedule::zone_states::ZoneStates;

/// Effects of a level: placed particles, the weather's ambient effects and wind, a host's effects, campfires,
/// zone fast modes, and the object motions of moving zones.
///
/// It decides what plays where in the level's particle simulation, which the renderer steps and draws.
pub(crate) struct LevelEffects {
  pending: LoaderOnce<Option<WorldLevelParticles>>,
  systems: Option<EffectSystems>,
  /// Particles that a reload replaced, which leave the scene with the next frame.
  replaced: Option<EffectSystems>,
  /// Hemi at the camera, available even when the particles cannot be read.
  hemi: CameraHemi,
  ambient: LevelAmbientEffects,
  /// Effects and lights a host plays.
  hosted: HostEffectPlayer,
  campfires: LevelCampfires,
  zones: ZoneFastModes,
  motions: LevelObjectMotions,
  /// Engine's clock at the last frame advanced.
  now: Duration,
}

/// Particles of the level once read: their simulation, shared with the renderer, and every placement.
struct EffectSystems {
  simulation: Arc<SharedParticleSimulation>,
  placed: Vec<PlacedEmitter>,
}

impl LevelEffects {
  pub(crate) fn start(source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> Self {
    Self {
      pending: Self::read_particles(source, workers),
      systems: None,
      replaced: None,
      hemi: CameraHemi::read(source, workers),
      ambient: LevelAmbientEffects::default(),
      hosted: HostEffectPlayer::new(),
      campfires: LevelCampfires::new(),
      zones: ZoneFastModes::start(source, workers),
      motions: LevelObjectMotions::new(source, workers),
      now: Duration::ZERO,
    }
  }

  /// Reads the level's particles on the workers.
  fn read_particles(
    source: &Arc<dyn WorldLevelSource>,
    workers: &LoadWorkers,
  ) -> LoaderOnce<Option<WorldLevelParticles>> {
    let reader: Arc<dyn WorldLevelSource> = Arc::clone(source);

    LoaderOnce::spawn(
      workers,
      "particles",
      &source.launch_inputs(workers, WorldLevelRead::Particles),
      move || {
        reader
          .read_particles()
          .inspect_err(|error| log::error!("The level's particles cannot be played: {error}"))
          .ok()
      },
    )
  }

  /// Reads the camera's hemi estimator again from `source`, whose collision form changed.
  pub(crate) fn reload_hemi(&mut self, source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) {
    self.hemi = CameraHemi::read(source, workers);
  }

  /// Reads the particles again from `source`.
  ///
  /// Every placement, the ambient effect and a host's effects leave with the next frame, and the new placements start
  /// afresh. The wind, campfires, object motions and a host's lights continue.
  pub(crate) fn reload(&mut self, source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) {
    // The renderer may be stepping them now, so only a frame, which begins with the step joined, empties them.
    if let Some(systems) = self.systems.take() {
      self.replaced = Some(systems);
    }

    self.pending = Self::read_particles(source, workers);
  }

  /// Ends everything that plays in particles a reload replaced, before anything else of the frame plays.
  ///
  /// The renderer draws their simulation until the new one reaches it.
  pub(crate) fn release_replaced(&mut self) {
    let Some(EffectSystems { simulation, placed }) = self.replaced.take() else {
      return;
    };
    let mut simulation: MutexGuard<'_, ParticleSimulation> = simulation.lock();

    self.ambient.release(&mut simulation);
    self.hosted.release(&mut simulation);

    for placed in placed {
      simulation.remove_emitter(placed.emitter);
    }
  }

  /// Reads object motions from `source`, a newer source of the same level, from now on; those `reload` names are read
  /// again.
  pub(crate) fn follow_motions(&mut self, source: &Arc<dyn WorldLevelSource>, reload: LevelParts) {
    self.motions.follow(source, reload);
  }

  /// Reads the zones again from `source`, whose spawn changed; the old zones keep switching until then.
  pub(crate) fn reload_zones(&mut self, source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) {
    self.zones.reload(source, workers);
  }

  /// Returns whether the loader has finished, with or without particles.
  pub(crate) fn is_read(&self) -> bool {
    !self.pending.is_pending()
  }

  /// Plays an ambient effect on the next frame without waiting, ending the current one.
  pub(crate) fn play_ambient_now(&mut self) {
    self.ambient.play_now();
  }

  /// Restarts the ambient effects as at the level's first frame, so a sequence depends only on its own frames.
  ///
  /// Placed particles and campfires continue.
  pub(crate) fn restart_ambient(&mut self) {
    let mut simulation: Option<MutexGuard<'_, ParticleSimulation>> =
      self.systems.as_ref().map(|systems| systems.simulation.lock());

    self.ambient.restart(simulation.as_deref_mut());
  }

  /// Reports the ambient effects as of the last frame; `None` until the particles are read.
  pub(crate) fn report_ambient(&self) -> Option<WorldAmbientReport> {
    self.systems.is_some().then(|| WorldAmbientReport {
      is_indoors: self.hemi.is_indoors(),
      ..self.ambient.report(self.now)
    })
  }

  /// Plays a host's effects and lights this frame, at engine time `now` and the places `places` finds.
  ///
  /// Effects start only when particles are read and drawn under `options`.
  pub(crate) fn play_hosted(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    options: &RenderViewOptions,
    hosted: HostedEffects<'_>,
    places: &mut AnchorPlaces<'_>,
    lights: &mut LevelLights,
    now: Duration,
  ) {
    let mut simulation: Option<MutexGuard<'_, ParticleSimulation>> =
      self.systems.as_ref().map(|systems| systems.simulation.lock());

    self.hosted.advance(
      updates,
      HostEffectSystems {
        simulation: simulation.as_deref_mut(),
        is_particle_drawn: options.is_particle_drawn(),
        lights,
      },
      hosted,
      places,
      now,
    );
  }

  /// Advances the ambient effects, campfires, zones and object motions by a frame, and plays their particles.
  ///
  /// `lights` follow the campfires, zones and motions of the frame. While particles are not drawn or ambient effects
  /// are off, the ambient effects behave as indoors: none starts, the current one stops, and the wind calms.
  pub(crate) fn advance(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    clocks: EffectClocks,
    LevelUpdateContext {
      options,
      toggles,
      ambient,
      eye,
      ..
    }: LevelUpdateContext<'_>,
    lights: &mut LevelLights,
  ) -> EffectsFrame {
    xrf_profiler::scope!("advance effects");

    let now: Duration = clocks.engine;

    self.now = now;

    let is_playing: bool = options.is_particle_drawn();

    self.take_read(updates);
    self.hemi.advance(eye, now);

    if let Some(systems) = &self.systems {
      let is_outdoors: bool = !self.hemi.is_indoors() && toggles.is_ambient_effect_played && is_playing;

      self
        .ambient
        .update(&mut systems.simulation.lock(), ambient, is_outdoors.then_some(eye), now);
    }

    // Campfires, moving zones and zone modes advance even when their particles are not drawn, since lights and sounds
    // follow them.
    self.campfires.prepare(CampfireState::of(toggles.is_campfire_lit), now);
    self.motions.prepare(clocks.level);
    self.zones.advance(eye, &mut self.motions);

    let placed: &[PlacedEmitter] = self.systems.as_ref().map_or(&[], |systems| &systems.placed);

    // A campfire turns from its first request on, so each is requested even while its particles are not drawn.
    for emitter in placed {
      if let WorldParticleSource::Campfire { id, .. } = emitter.source {
        self.campfires.get(id);
      }
    }

    let mut motions: HashMap<String, ObjectMotionPose> = HashMap::new();

    for name in placed
      .iter()
      .filter_map(|emitter| emitter.motion.as_deref())
      .chain(lights.list_motions())
    {
      if !motions.contains_key(name)
        && let Some(pose) = self.motions.get_pose(name)
      {
        motions.insert(name.to_owned(), pose);
      }
    }

    let light_states: HashMap<ProxyHandle<RenderPlacedLight>, RenderLightState> = lights.list_states(
      clocks.level,
      LightConditions {
        campfires: &mut self.campfires,
        slow_zones: self.zones.list_slow(),
        motions: &motions,
        is_detector_hidden_lit: toggles.is_spawned_detector_hidden,
      },
    );
    let gust: AmbientGust = self.ambient.get_gust();

    if is_playing && let Some(systems) = &mut self.systems {
      Self::place(
        systems,
        PlacedWorld {
          wind: gust.get_velocity(),
          zones: &self.zones,
          toggles,
        },
        &mut self.campfires,
        &motions,
        now,
      );
    }

    EffectsFrame {
      gust,
      light_states,
      motions,
      camera_hemi: self.hemi.get_smooth(),
      open_sky: self.hemi.get_open_sky(),
      started_effect: self.ambient.take_started(),
    }
  }

  /// Takes the particles once read: adds an emitter for each placement, and hands the simulation to the scene.
  pub(crate) fn take_read(&mut self, updates: &mut Vec<RenderSceneUpdate>) {
    let Some(Some(read)) = self.pending.take() else {
      return;
    };
    let WorldLevelParticles {
      library,
      profile,
      placements,
      sprites,
      collider,
    } = read;
    let mut simulation: ParticleSimulation = ParticleSimulation::new(library, profile, collider);
    let placed: Vec<PlacedEmitter> = placements
      .into_iter()
      .zip(1_i32..)
      .map(|(placement, seed)| PlacedEmitter {
        emitter: simulation.add_emitter(Mat4::from_cols_array(&placement.transform), seed, false),
        source: placement.source,
        motion: placement.motion,
        campfire_lit: None,
      })
      .collect();

    log::info!("Level particles {} placed systems", placed.len());

    let simulation: Arc<SharedParticleSimulation> = Arc::new(SharedParticleSimulation::new(simulation));

    updates.push(RenderSceneUpdate::SetPart(RenderLevelPart::Particles(
      RenderLevelParticles {
        simulation: Arc::clone(&simulation) as Arc<dyn RenderParticleSimulation>,
        sprites,
      },
    )));
    self.systems = Some(EffectSystems { simulation, placed });
  }

  /// Plays the effects of each placement, after moving one that a motion carries.
  ///
  /// - A planted system always plays.
  /// - A zone's idle effect plays while the zone is enabled, except while slow mode stops it (`o_switch_2_slow`); it
  ///   starts afresh when the zone is fast again (`o_switch_2_fast`).
  /// - A campfire's effects follow its state as in `CZoneCampfire`, with its idle particles carried by the wind.
  /// - An artefact's plays while the artefact shows; for a detector-hidden one the toggles decide.
  fn place(
    EffectSystems { simulation, placed }: &mut EffectSystems,
    PlacedWorld { wind, zones, toggles }: PlacedWorld<'_>,
    campfires: &mut LevelCampfires,
    motions: &HashMap<String, ObjectMotionPose>,
    now: Duration,
  ) {
    let mut simulation: MutexGuard<'_, ParticleSimulation> = simulation.lock();

    for PlacedEmitter {
      emitter,
      source,
      motion,
      campfire_lit,
    } in placed
    {
      let emitter: ProxyHandle<ParticleEmitter> = *emitter;

      if let Some(pose) = motion.as_ref().and_then(|name| motions.get(name)) {
        simulation.move_emitter(emitter, pose.transform, pose.velocity);
      }

      let is_idle_stopped: bool = source.get_zone().is_some_and(|id| zones.is_idle_stopped(id));

      match source {
        WorldParticleSource::Static { name } => simulation.play(emitter, PlacedEffect::Idle, name, now),
        WorldParticleSource::Zone { .. } if is_idle_stopped => {
          simulation.stop(emitter, PlacedEffect::Idle, ParticleStop::AtOnce);
        }
        WorldParticleSource::Zone { idle, .. } => simulation.play(emitter, PlacedEffect::Idle, idle, now),
        WorldParticleSource::Artefact {
          is_detector_hidden: true,
          ..
        } if !toggles.is_spawned_detector_hidden => {
          simulation.stop(emitter, PlacedEffect::Idle, ParticleStop::AtOnce);
        }
        WorldParticleSource::Artefact { idle, .. } => simulation.play(emitter, PlacedEffect::Idle, idle, now),
        WorldParticleSource::Campfire {
          id,
          idle,
          disabled,
          enabling,
        } => {
          let campfire: CampfireFrame = campfires.get_frame(*id);

          match campfire_lit.replace(campfire.is_lit) {
            // A campfire placed while out plays its disabled effect once.
            None if !campfire.is_lit => simulation.play(emitter, PlacedEffect::Disabled, disabled, now),
            // A turn plays its effects (`GoEnabledState`, `GoDisabledState`). One that ended while particles were
            // hidden leaves only what its final state keeps.
            Some(was_lit) if was_lit != campfire.is_lit => {
              if campfire.is_lit {
                simulation.stop(emitter, PlacedEffect::Disabled, ParticleStop::AtOnce);

                if campfire.is_turning {
                  simulation.play(emitter, PlacedEffect::Enabling, enabling, now);
                }
              } else if campfire.is_turning {
                simulation.play(emitter, PlacedEffect::Disabled, disabled, now);
              }
            }
            _ => {}
          }

          // The zone's idle effect behind the campfire's gates: it plays while lit unless slow mode stops it, replacing
          // the enabling effect, and stops while out or while slow mode stops it.
          if campfire.is_lit && !is_idle_stopped {
            if campfire.can_play_idle {
              simulation.play(emitter, PlacedEffect::Idle, idle, now);
              simulation.stop(emitter, PlacedEffect::Enabling, ParticleStop::AtOnce);
            }
          } else if campfire.can_stop_idle {
            simulation.stop(emitter, PlacedEffect::Idle, ParticleStop::AtOnce);
          }

          simulation.carry(emitter, PlacedEffect::Idle, wind);
        }
      }
    }
  }
}

/// State of the campfires, zone modes and object motions after the last `advance`, which zone sounds follow as their
/// particles do.
impl ZoneStates for LevelEffects {
  fn get_campfire(&mut self, id: SpawnId) -> CampfireFrame {
    self.campfires.get_frame(id)
  }

  fn is_idle_stopped(&self, id: SpawnId) -> bool {
    self.zones.is_idle_stopped(id)
  }

  fn get_pose(&mut self, motion: &str) -> Option<ObjectMotionPose> {
    self.motions.get_pose(motion)
  }
}
