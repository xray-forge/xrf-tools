use std::sync::Arc;
use std::time::Duration;

use xrf_collections::HashMap;
use xrf_engine_target::XrayEngine;
use xrf_math::glam::Mat4;
use xrf_particles::ParticleLibrary;
use xrf_renderer_contract::{
  AmbientGust, LevelParts, PlacedEffect, RenderEmitter, RenderLevelPart, RenderLevelParticles, RenderMotionPose,
  RenderParticleDefinitions, RenderParticleSource, RenderSceneUpdate, RenderViewOptions,
};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_streaming::LoadWorkers;

use crate::contract::weather::world_ambient_report::WorldAmbientReport;
use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::ambient::ambient_systems::AmbientSystems;
use crate::level::ambient::level_ambient_effects::LevelAmbientEffects;
use crate::level::effects::camera_hemi::CameraHemi;
use crate::level::effects::campfire_frame::CampfireFrame;
use crate::level::effects::campfire_state::CampfireState;
use crate::level::effects::effect_clocks::EffectClocks;
use crate::level::effects::effects_frame::EffectsFrame;
use crate::level::effects::hosted_sockets::HostedSockets;
use crate::level::effects::level_campfires::LevelCampfires;
use crate::level::effects::level_object_motions::LevelObjectMotions;
use crate::level::effects::placed_emitter::PlacedEmitter;
use crate::level::effects::placed_world::PlacedWorld;
use crate::level::effects::socket_effects::SocketEffects;
use crate::level::effects::socket_places::SocketPlaces;
use crate::level::effects::socket_systems::SocketSystems;
use crate::level::effects::zone_fast_modes::ZoneFastModes;
use crate::level::level_update_context::LevelUpdateContext;
use crate::level::loading::loader_once::LoaderOnce;
use crate::sound::schedule::zone_states::ZoneStates;

/// A level's effects as the world plays them: its particle systems, read on a loader thread and each placed at an
/// emitter of the scene's; the weather's ambient effects and the wind they bring; what a host plays at its objects'
/// sockets; its campfires' switching; its zones' fast and slow modes; and the object motions its moving zones follow.
/// Its posts tell the scene what plays where; the scene simulates and draws it, and tells which effects finished.
pub(crate) struct LevelEffects {
  pending: LoaderOnce<Option<RenderLevelParticles>>,
  systems: Option<EffectSystems>,
  /// How lit the camera stands, read with the level and kept whether or not its particles read.
  hemi: CameraHemi,
  emitters: ProxyAllocator<RenderEmitter>,
  /// The emitters whose effects finished and that the ambient effects have not yet been told of.
  finished: Vec<ProxyHandle<RenderEmitter>>,
  ambient: LevelAmbientEffects,
  /// What a host plays at its objects' sockets.
  sockets: SocketEffects,
  campfires: LevelCampfires,
  zones: ZoneFastModes,
  motions: LevelObjectMotions,
  /// The engine's clock at the last frame it moved on.
  now: Duration,
}

/// What the read particles keep: what the ambient effects check their effects against, and every placement.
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
      sockets: SocketEffects::new(),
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
  ) -> LoaderOnce<Option<RenderLevelParticles>> {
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

  /// Reads the camera's hemi estimator again from `source`, a next source whose collision form changed.
  pub(crate) fn reload_hemi(&mut self, source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) {
    self.hemi = CameraHemi::read(source, workers);
  }

  /// Reads the particles again from `source`: every placement's emitter, the ambient effect and the sockets' effects
  /// playing leave the scene with what plays at them, and the particles read are placed afresh. The wind, the
  /// campfires, the object motions and the sockets' lights go on as they were.
  pub(crate) fn reload(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    source: &Arc<dyn WorldLevelSource>,
    workers: &LoadWorkers,
  ) {
    self.ambient.release(updates, &mut self.emitters);
    self.sockets.release(updates, &mut self.emitters);

    for emitter in self.systems.take().into_iter().flat_map(|systems| systems.placed) {
      self.emitters.free(emitter.handle);
      updates.push(RenderSceneUpdate::RemoveEmitter(emitter.handle));
    }

    self.finished.clear();
    self.pending = Self::read_particles(source, workers);
  }

  /// Reads its object motions from `source`, a next source of the same level, from now on, every one read again where
  /// `reload` names them.
  pub(crate) fn follow_motions(&mut self, source: &Arc<dyn WorldLevelSource>, reload: LevelParts) {
    self.motions.follow(source, reload);
  }

  /// Reads the zones again from `source`, a next source whose spawn changed; they switch on as they were until read.
  pub(crate) fn reload_zones(&mut self, source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) {
    self.zones.reload(source, workers);
  }

  /// Whether its loader has answered, whatever it answered.
  pub(crate) fn is_read(&self) -> bool {
    !self.pending.is_pending()
  }

  /// Plays an ambient effect on the next frame, ending the one playing, without waiting.
  pub(crate) fn play_ambient_now(&mut self) {
    self.ambient.play_now();
  }

  /// Starts the ambient effects afresh, as at the level's first frame, so what a sequence plays depends on its own
  /// frames alone. The placed particles and the campfires go on as they were.
  pub(crate) fn restart_ambient(&mut self, updates: &mut Vec<RenderSceneUpdate>) {
    self.ambient.restart(updates, &mut self.emitters);
  }

  /// Where the ambient effects stand as of the last frame, none until the particles are read.
  pub(crate) fn report_ambient(&self) -> Option<WorldAmbientReport> {
    self.systems.is_some().then(|| WorldAmbientReport {
      is_indoors: self.hemi.is_indoors(),
      ..self.ambient.report(self.now)
    })
  }

  /// Takes the effects the scene finished, which the ambient effects are told of on their next update.
  pub(crate) fn note_finished(&mut self, finished: Vec<(ProxyHandle<RenderEmitter>, PlacedEffect)>) {
    self.finished.extend(finished.into_iter().map(|(handle, _)| handle));
  }

  /// Whether the scene plays particles as a view is drawn with `options`: shown, and lit.
  fn is_playing(options: &RenderViewOptions) -> bool {
    options.show.is_particled && options.mode.is_lit
  }

  /// Plays what a host plays at its objects' sockets this frame, before `advance` tells the ambient effects of the
  /// effects finished: the effects `hosted` names, started while a view drawn with `options` shows particles and they
  /// are read, and the lights it stands, each where `places` finds its socket.
  pub(crate) fn play_sockets(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    options: &RenderViewOptions,
    hosted: HostedSockets<'_>,
    places: &mut SocketPlaces<'_>,
  ) {
    let library: Option<&ParticleLibrary> = self
      .systems
      .as_ref()
      .filter(|_| Self::is_playing(options))
      .map(|systems| &*systems.library);

    self.sockets.advance(
      updates,
      SocketSystems {
        emitters: &mut self.emitters,
        finished: &self.finished,
        library,
      },
      hosted,
      places,
    );
  }

  /// Moves the ambient effects, campfires and object motions on a frame and posts what the scene plays.
  ///
  /// `light_campfires` and `light_motions` are those the level's lights follow. While particles are not drawn or the
  /// ambient effects are off, they play as though indoors: none starts, what plays stops, and the wind calms.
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
    light_campfires: &[u16],
    light_motions: &[String],
  ) -> EffectsFrame {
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

    // The campfires switch, the moving zones move and the zones run fast or slow whether or not their particles are
    // drawn, so their lights and sounds follow them alike.
    self.campfires.prepare(CampfireState::of(toggles.is_campfire_lit), now);
    self.motions.prepare(clocks.level);
    self.zones.advance(eye, &mut self.motions);

    let placed: &[PlacedEmitter] = self.systems.as_ref().map_or(&[], |systems| &systems.placed);
    let mut campfire_shares: HashMap<u16, f32> = HashMap::new();
    let mut motions: HashMap<String, RenderMotionPose> = HashMap::new();

    for id in placed
      .iter()
      .filter_map(|emitter| match *emitter.source {
        RenderParticleSource::Campfire { id, .. } => Some(id),
        _ => None,
      })
      .chain(light_campfires.iter().copied())
    {
      campfire_shares.insert(id, self.campfires.get_light_share(id));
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
      campfire_shares,
      slow_zones: self.zones.list_slow().clone(),
      motions,
      camera_hemi: self.hemi.get_smooth(),
      open_sky: self.hemi.get_open_sky(),
      started_effect: self.ambient.take_started(),
    }
  }

  /// Takes the particles once their loader read them: posts what they are made from and an emitter for each placement.
  pub(crate) fn take_read(&mut self, updates: &mut Vec<RenderSceneUpdate>) {
    let Some(Some(read)) = self.pending.take() else {
      return;
    };
    let RenderLevelParticles {
      library,
      profile,
      placements,
      surfaces,
      collider,
    } = read;

    updates.push(RenderSceneUpdate::SetPart(RenderLevelPart::Particles(
      RenderParticleDefinitions {
        library: Arc::clone(&library),
        profile,
        surfaces,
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

  /// Plays what each placement's source plays: a planted system always; a zone's idle effect while it is enabled,
  /// stopped while its zone's slow mode stops it (`o_switch_2_slow`) and played afresh once it runs fast
  /// (`o_switch_2_fast`); a campfire's as `CZoneCampfire` switches them, following its campfire's state, its idle
  /// particles carried by the wind; an artefact's while it shows, which for one a detector must reveal is while the
  /// toggles show those. A placement a motion carries moves first.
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

      let source: Arc<RenderParticleSource> = Arc::clone(&emitter.source);
      let is_idle_stopped: bool = source.get_zone().is_some_and(|id| zones.is_idle_stopped(id));

      match &*source {
        RenderParticleSource::Static { name } => emitter.play(updates, PlacedEffect::Idle, name),
        RenderParticleSource::Zone { .. } if is_idle_stopped => emitter.stop(updates, PlacedEffect::Idle),
        RenderParticleSource::Zone { idle, .. } => emitter.play(updates, PlacedEffect::Idle, idle),
        RenderParticleSource::Artefact {
          is_detector_hidden: true,
          ..
        } if !toggles.is_spawned_detector_hidden => emitter.stop(updates, PlacedEffect::Idle),
        RenderParticleSource::Artefact { idle, .. } => emitter.play(updates, PlacedEffect::Idle, idle),
        RenderParticleSource::Campfire {
          id,
          idle,
          disabled,
          enabling,
        } => {
          let campfire: CampfireFrame = campfires.get_frame(*id);

          match emitter.campfire_lit {
            // One placed out from the first plays its disabled effect once.
            None if !campfire.is_lit => emitter.play(updates, PlacedEffect::Disabled, disabled),
            // A turn plays its effects (`GoEnabledState`, `GoDisabledState`); one that ended while nothing was placed,
            // the particles hidden, leaves only what the state it settled in keeps.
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

          // The zone's idle effect through the campfire's gates: played while lit and not stopped by its slow mode,
          // taking over from the enabling one; stopped while out, or while its slow mode stops it.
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

/// The campfires, the zones' modes and the object motions as the last `advance` moved them on, which the zones' sounds
/// follow as their particles do.
impl ZoneStates for LevelEffects {
  fn get_campfire(&mut self, id: u16) -> CampfireFrame {
    self.campfires.get_frame(id)
  }

  fn is_idle_stopped(&self, id: u16) -> bool {
    self.zones.is_idle_stopped(id)
  }

  fn get_pose(&mut self, motion: &str) -> Option<RenderMotionPose> {
    self.motions.get_pose(motion)
  }
}
