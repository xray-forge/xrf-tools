use std::sync::Arc;
use std::time::Duration;

use xray_spawn::SpawnId;
use xrf_collections::HashMap;
use xrf_engine_target::XrayEngine;
use xrf_math::glam::Mat4;
use xrf_particles::ParticleLibrary;
use xrf_renderer_contract::{
  AmbientGust, LevelParts, PlacedEffect, RenderEmitter, RenderLevelPart, RenderMotionPose, RenderParticleDefinitions,
  RenderPlacedLight, RenderSceneUpdate, RenderViewOptions,
};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_streaming::LoadWorkers;
use xrf_visual::LightGroupId;

use crate::contract::weather::world_ambient_report::WorldAmbientReport;
use crate::host::particle::world_level_particles::WorldLevelParticles;
use crate::host::particle::world_particle_source::WorldParticleSource;
use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::ambient::ambient_systems::AmbientSystems;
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
use crate::level::effects::placed_emitter::PlacedEmitter;
use crate::level::effects::placed_world::PlacedWorld;
use crate::level::effects::zone_fast_modes::ZoneFastModes;
use crate::level::level_update_context::LevelUpdateContext;
use crate::level::loading::loader_once::LoaderOnce;
use crate::sound::schedule::zone_states::ZoneStates;

/// Effects of a level: placed particles, the weather's ambient effects and wind, a host's effects, campfires,
/// zone fast modes, and the object motions of moving zones.
///
/// Its updates tell the scene what plays where; the scene simulates and draws it, and reports which effects finished.
pub(crate) struct LevelEffects {
  pending: LoaderOnce<Option<WorldLevelParticles>>,
  systems: Option<EffectSystems>,
  /// Hemi at the camera, available even when the particles cannot be read.
  hemi: CameraHemi,
  emitters: ProxyAllocator<RenderEmitter>,
  /// Emitters with finished effects, not yet reported to the ambient effects.
  finished: Vec<ProxyHandle<RenderEmitter>>,
  ambient: LevelAmbientEffects,
  /// Effects and lights a host plays.
  hosted: HostEffectPlayer,
  campfires: LevelCampfires,
  zones: ZoneFastModes,
  motions: LevelObjectMotions,
  /// Engine's clock at the last frame advanced.
  now: Duration,
}

/// Parts of the read particles that are kept: the library that ambient effects are checked against, and every
/// placement.
struct EffectSystems {
  library: Arc<ParticleLibrary>,
  engine: XrayEngine,
  placed: Vec<PlacedEmitter>,
}

impl LevelEffects {
  pub(crate) fn start(source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> Self {
    Self {
      pending: Self::read_particles(source, workers),
      systems: None,
      hemi: CameraHemi::read(source, workers),
      emitters: ProxyAllocator::new(),
      finished: Vec::new(),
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
  /// Every placement, the ambient effect and a host's effects leave the scene, and the new placements start afresh.
  /// The wind, campfires, object motions and a host's lights continue.
  pub(crate) fn reload(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    source: &Arc<dyn WorldLevelSource>,
    workers: &LoadWorkers,
  ) {
    self.ambient.release(updates, &mut self.emitters);
    self.hosted.release(updates, &mut self.emitters);

    for emitter in self.systems.take().into_iter().flat_map(|systems| systems.placed) {
      self.emitters.free(emitter.handle);
      updates.push(RenderSceneUpdate::RemoveEmitter(emitter.handle));
    }

    self.finished.clear();
    self.pending = Self::read_particles(source, workers);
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
  pub(crate) fn restart_ambient(&mut self, updates: &mut Vec<RenderSceneUpdate>) {
    self.ambient.restart(updates, &mut self.emitters);
  }

  /// Reports the ambient effects as of the last frame; `None` until the particles are read.
  pub(crate) fn report_ambient(&self) -> Option<WorldAmbientReport> {
    self.systems.is_some().then(|| WorldAmbientReport {
      is_indoors: self.hemi.is_indoors(),
      ..self.ambient.report(self.now)
    })
  }

  /// Records the effects the scene finished, for the next update of the ambient effects.
  pub(crate) fn note_finished(&mut self, finished: Vec<(ProxyHandle<RenderEmitter>, PlacedEffect)>) {
    self.finished.extend(finished.into_iter().map(|(handle, _)| handle));
  }

  /// Returns whether a view drawn with `options` plays particles: they are shown, and the view is lit.
  fn is_playing(options: &RenderViewOptions) -> bool {
    options.show.is_particled && options.mode.is_lit
  }

  /// Plays a host's effects and lights this frame, at the places `places` finds.
  ///
  /// Effects start only when particles are read and drawn under `options`. Call it before `advance`, which hands the
  /// finished effects to the ambient effects.
  pub(crate) fn play_hosted(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    options: &RenderViewOptions,
    hosted: HostedEffects<'_>,
    places: &mut AnchorPlaces<'_>,
    light_handles: &mut ProxyAllocator<RenderPlacedLight>,
  ) {
    let library: Option<&ParticleLibrary> = self
      .systems
      .as_ref()
      .filter(|_| Self::is_playing(options))
      .map(|systems| &*systems.library);

    self.hosted.advance(
      updates,
      HostEffectSystems {
        emitters: &mut self.emitters,
        light_handles,
        finished: &self.finished,
        library,
      },
      hosted,
      places,
    );
  }

  /// Advances the ambient effects, campfires, zones and object motions by a frame and posts what the scene plays.
  ///
  /// `light_campfires` and `light_motions` are those the level's lights follow. While particles are not drawn or
  /// ambient effects are off, the ambient effects behave as indoors: none starts, the current one stops, and the wind
  /// calms.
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
    light_campfires: &[SpawnId],
    light_motions: &[String],
  ) -> EffectsFrame {
    xrf_profiler::scope!("advance effects");

    let now: Duration = clocks.engine;

    self.now = now;

    let is_playing: bool = Self::is_playing(options);

    self.take_read(updates);
    self.hemi.advance(eye, now);

    if let Some(systems) = &mut self.systems {
      let is_outdoors: bool = !self.hemi.is_indoors() && toggles.is_ambient_effect_played && is_playing;

      self.ambient.update(
        updates,
        AmbientSystems {
          library: &systems.library,
          engine: systems.engine,
          emitters: &mut self.emitters,
          finished: &std::mem::take(&mut self.finished),
        },
        ambient,
        is_outdoors.then_some(eye),
        now,
      );
    }

    // Campfires, moving zones and zone modes advance even when their particles are not drawn, since lights and sounds
    // follow them.
    self.campfires.prepare(CampfireState::of(toggles.is_campfire_lit), now);
    self.motions.prepare(clocks.level);
    self.zones.advance(eye, &mut self.motions);

    let placed: &[PlacedEmitter] = self.systems.as_ref().map_or(&[], |systems| &systems.placed);
    // A zone running slow puts out the light that follows its slow mode (`o_switch_2_slow`). A campfire's light fades
    // with its switching alone (`UpdateWorkload`), so its share replaces that of a slow zone.
    let mut light_shares: HashMap<LightGroupId, f32> = self
      .zones
      .list_slow()
      .iter()
      .map(|id| (LightGroupId::from(*id), 0.0))
      .collect();
    let mut motions: HashMap<String, RenderMotionPose> = HashMap::new();

    for id in placed
      .iter()
      .filter_map(|emitter| match *emitter.source {
        WorldParticleSource::Campfire { id, .. } => Some(id),
        _ => None,
      })
      .chain(light_campfires.iter().copied())
    {
      light_shares.insert(LightGroupId::from(id), self.campfires.get_light_share(id));
    }

    for name in placed
      .iter()
      .filter_map(|emitter| emitter.motion.as_deref())
      .chain(light_motions.iter().map(String::as_str))
    {
      if !motions.contains_key(name)
        && let Some(pose) = self.motions.get_pose(name)
      {
        motions.insert(name.to_owned(), pose);
      }
    }

    let gust: AmbientGust = self.ambient.get_gust();

    if is_playing && let Some(systems) = &mut self.systems {
      Self::place(
        updates,
        systems,
        PlacedWorld {
          wind: gust.get_velocity(),
          zones: &self.zones,
          toggles,
        },
        &mut self.campfires,
        &motions,
      );
    }

    EffectsFrame {
      gust,
      light_shares,
      motions,
      camera_hemi: self.hemi.get_smooth(),
      open_sky: self.hemi.get_open_sky(),
      started_effect: self.ambient.take_started(),
    }
  }

  /// Takes the particles once read: posts their library and an emitter for each placement.
  pub(crate) fn take_read(&mut self, updates: &mut Vec<RenderSceneUpdate>) {
    let Some(Some(read)) = self.pending.take() else {
      return;
    };
    let WorldLevelParticles {
      library,
      profile,
      placements,
      materials,
      collider,
    } = read;

    updates.push(RenderSceneUpdate::SetPart(RenderLevelPart::Particles(
      RenderParticleDefinitions {
        library: Arc::clone(&library),
        profile,
        materials,
        collider,
      },
    )));

    let placed: Vec<PlacedEmitter> = placements
      .into_iter()
      .zip(1_i32..)
      .map(|(placement, seed)| {
        let handle: ProxyHandle<RenderEmitter> = self.emitters.allocate();
        let transform: Mat4 = Mat4::from_cols_array(&placement.transform);

        updates.push(RenderSceneUpdate::AddEmitter {
          handle,
          transform,
          seed,
          is_first_person: false,
        });

        PlacedEmitter::new(handle, placement.source, transform, placement.motion)
      })
      .collect();

    log::info!("Level particles {} placed systems", placed.len());

    self.systems = Some(EffectSystems {
      library,
      engine: profile.get_engine(),
      placed,
    });
  }

  /// Plays the effects of each placement, after moving one that a motion carries.
  ///
  /// - A planted system always plays.
  /// - A zone's idle effect plays while the zone is enabled, except while slow mode stops it (`o_switch_2_slow`); it
  ///   starts afresh when the zone is fast again (`o_switch_2_fast`).
  /// - A campfire's effects follow its state as in `CZoneCampfire`, with its idle particles carried by the wind.
  /// - An artefact's plays while the artefact shows; for a detector-hidden one the toggles decide.
  fn place(
    updates: &mut Vec<RenderSceneUpdate>,
    systems: &mut EffectSystems,
    PlacedWorld { wind, zones, toggles }: PlacedWorld<'_>,
    campfires: &mut LevelCampfires,
    motions: &HashMap<String, RenderMotionPose>,
  ) {
    for emitter in &mut systems.placed {
      if let Some(pose) = emitter.motion.as_ref().and_then(|name| motions.get(name)) {
        emitter.move_to(updates, pose.transform, pose.velocity);
      }

      let source: Arc<WorldParticleSource> = Arc::clone(&emitter.source);
      let is_idle_stopped: bool = source.get_zone().is_some_and(|id| zones.is_idle_stopped(id));

      match &*source {
        WorldParticleSource::Static { name } => emitter.play(updates, PlacedEffect::Idle, name),
        WorldParticleSource::Zone { .. } if is_idle_stopped => emitter.stop(updates, PlacedEffect::Idle),
        WorldParticleSource::Zone { idle, .. } => emitter.play(updates, PlacedEffect::Idle, idle),
        WorldParticleSource::Artefact {
          is_detector_hidden: true,
          ..
        } if !toggles.is_spawned_detector_hidden => emitter.stop(updates, PlacedEffect::Idle),
        WorldParticleSource::Artefact { idle, .. } => emitter.play(updates, PlacedEffect::Idle, idle),
        WorldParticleSource::Campfire {
          id,
          idle,
          disabled,
          enabling,
        } => {
          let campfire: CampfireFrame = campfires.get_frame(*id);

          match emitter.campfire_lit {
            // A campfire placed while out plays its disabled effect once.
            None if !campfire.is_lit => emitter.play(updates, PlacedEffect::Disabled, disabled),
            // A turn plays its effects (`GoEnabledState`, `GoDisabledState`). One that ended while particles were
            // hidden leaves only what its final state keeps.
            Some(was_lit) if was_lit != campfire.is_lit => {
              if campfire.is_lit {
                emitter.stop(updates, PlacedEffect::Disabled);

                if campfire.is_turning {
                  emitter.play(updates, PlacedEffect::Enabling, enabling);
                }
              } else if campfire.is_turning {
                emitter.play(updates, PlacedEffect::Disabled, disabled);
              }
            }
            _ => {}
          }

          emitter.campfire_lit = Some(campfire.is_lit);

          // The zone's idle effect behind the campfire's gates: it plays while lit unless slow mode stops it, replacing
          // the enabling effect, and stops while out or while slow mode stops it.
          if campfire.is_lit && !is_idle_stopped {
            if campfire.can_play_idle {
              emitter.play(updates, PlacedEffect::Idle, idle);
              emitter.stop(updates, PlacedEffect::Enabling);
            }
          } else if campfire.can_stop_idle {
            emitter.stop(updates, PlacedEffect::Idle);
          }

          emitter.carry(updates, PlacedEffect::Idle, wind);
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

  fn get_pose(&mut self, motion: &str) -> Option<RenderMotionPose> {
    self.motions.get_pose(motion)
  }
}
