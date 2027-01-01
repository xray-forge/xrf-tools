use std::sync::Arc;

use xrf_collections::{HashMap, HashSet};
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_particles::ParticleLibrary;
use xrf_renderer_contract::{EngineSpace, PlacedEffect, RenderEmitter, RenderPlacedLight, RenderSceneUpdate};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_visual::{LightDescription, LightKind};

use crate::host::object::world_effect_key::WorldEffectKey;
use crate::host::object::world_host_anchor::WorldHostAnchor;
use crate::host::object::world_host_effect::WorldHostEffect;
use crate::host::object::world_host_light::WorldHostLight;
use crate::host::object::world_host_sustained_effect::WorldHostSustainedEffect;
use crate::level::effects::anchor_place::AnchorPlace;
use crate::level::effects::anchor_places::AnchorPlaces;
use crate::level::effects::host_effect_systems::HostEffectSystems;
use crate::level::effects::hosted_effects::HostedEffects;
use crate::level::effects::playing_host_effect::PlayingHostEffect;

/// First seed of the simulations of a host's effects, clear of the seeds of placed systems and ambient effects.
const FIRST_EFFECT_SEED: i32 = 1 << 25;

/// Player of a host's effects and lights, such as those of a weapon's shot at its fire point and of an explosion at its
/// place.
///
/// Each effect plays at its own emitter, placed in engine space, and is removed once its particles have died. One played
/// once follows its anchor if asked. A sustained one follows its anchor while it is listed, and is then stopped and left
/// to die out. Each light exists in the scene only while its host lists it.
///
/// At a first-person socket an effect keeps its true place, since its particles are drawn through the first-person
/// lens. A light is placed where the lens shows the socket, since it lights the world around it.
pub(crate) struct HostEffectPlayer {
  /// Effects played once, and sustained ones that die out.
  playing: Vec<PlayingHostEffect>,
  /// Emitters of the listed sustained effects; `None` for one whose particles all died or that no effect or group is, so
  /// that it does not start again.
  sustained: HashMap<WorldEffectKey, Option<ProxyHandle<RenderEmitter>>>,
  /// Placed lights by their host's keys, and the buffer the next frame's are collected in.
  lights: HashMap<WorldEffectKey, ProxyHandle<RenderPlacedLight>>,
  standing: HashMap<WorldEffectKey, ProxyHandle<RenderPlacedLight>>,
  played: i32,
  /// Effects missing from the library, each logged once.
  unknown: HashSet<Arc<str>>,
}

impl HostEffectPlayer {
  pub(crate) fn new() -> Self {
    Self {
      playing: Vec::new(),
      sustained: HashMap::new(),
      lights: HashMap::new(),
      standing: HashMap::new(),
      played: 0,
      unknown: HashSet::new(),
    }
  }

  /// Removes effects whose particles died, or all of them when `hosted` restarts, moves the following ones, starts the
  /// effects of `hosted`, and updates its sustained effects and lights.
  ///
  /// An effect starts, and a light exists, only when `places` finds its anchor.
  pub(crate) fn advance(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    mut systems: HostEffectSystems<'_>,
    hosted: HostedEffects<'_>,
    places: &mut AnchorPlaces<'_>,
  ) {
    if hosted.is_restart {
      self.release(updates, systems.emitters);
    }

    self.playing.retain(|effect| {
      let is_finished: bool = systems.finished.contains(&effect.emitter);

      if is_finished {
        systems.emitters.free(effect.emitter);
        updates.push(RenderSceneUpdate::RemoveEmitter(effect.emitter));
      }

      !is_finished
    });

    for effect in &self.playing {
      if let Some(place) = effect.following.as_ref().and_then(|anchor| places.find(anchor)) {
        updates.push(RenderSceneUpdate::MoveEmitter {
          handle: effect.emitter,
          transform: EngineSpace::mirror_transform(place.transform),
          velocity: Vec3::ZERO,
        });
      }
    }

    for effect in hosted.effects {
      self.start(updates, &mut systems, effect, places);
    }

    self.sustain(updates, &mut systems, hosted.sustained, places);
    self.stand(updates, systems.light_handles, hosted.lights, places);
  }

  /// Removes every playing effect and its particles from the scene; the lights stay.
  pub(crate) fn release(&mut self, updates: &mut Vec<RenderSceneUpdate>, emitters: &mut ProxyAllocator<RenderEmitter>) {
    let playing = self.playing.drain(..).map(|effect| effect.emitter);

    for emitter in playing.chain(self.sustained.drain().filter_map(|(_, emitter)| emitter)) {
      emitters.free(emitter);
      updates.push(RenderSceneUpdate::RemoveEmitter(emitter));
    }
  }

  /// Plays `effect` once at its anchor.
  fn start(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    systems: &mut HostEffectSystems<'_>,
    effect: &WorldHostEffect,
    places: &mut AnchorPlaces<'_>,
  ) {
    if let Some(place) = places.find(&effect.anchor)
      && let Some(emitter) = self.play(updates, systems, &effect.particles, &place)
    {
      self.playing.push(PlayingHostEffect {
        emitter,
        following: match &effect.anchor {
          WorldHostAnchor::Position(_) => None,
          anchor => effect.is_following.then(|| anchor.clone()),
        },
      });
    }
  }

  /// Starts the effects new in `sustained`, moves all of them with their anchors, and stops the earlier ones that are
  /// not among them.
  ///
  /// One whose anchor is not found stays where it was.
  fn sustain(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    systems: &mut HostEffectSystems<'_>,
    sustained: &[WorldHostSustainedEffect],
    places: &mut AnchorPlaces<'_>,
  ) {
    let listed: HashSet<WorldEffectKey> = sustained.iter().map(|effect| effect.key).collect();

    for (_, emitter) in self.sustained.extract_if(|key, _| !listed.contains(key)) {
      if let Some(emitter) = emitter {
        updates.push(RenderSceneUpdate::StopEffect {
          handle: emitter,
          effect: PlacedEffect::Idle,
          is_deferred: true,
        });
        self.playing.push(PlayingHostEffect {
          emitter,
          following: None,
        });
      }
    }

    for playing in self.sustained.values_mut() {
      if let Some(emitter) = playing.take_if(|emitter| systems.finished.contains(emitter)) {
        systems.emitters.free(emitter);
        updates.push(RenderSceneUpdate::RemoveEmitter(emitter));
      }
    }

    // Without a library, an effect starts once there is one.
    if systems.library.is_none() {
      return;
    }

    for effect in sustained {
      let Some(place) = places.find(&effect.anchor) else {
        continue;
      };
      let emitter: Option<ProxyHandle<RenderEmitter>> = match self.sustained.get(&effect.key) {
        Some(emitter) => *emitter,
        None => {
          let emitter: Option<ProxyHandle<RenderEmitter>> = self.play(updates, systems, &effect.particles, &place);

          self.sustained.insert(effect.key, emitter);

          emitter
        }
      };

      if let Some(emitter) = emitter {
        updates.push(RenderSceneUpdate::MoveEmitter {
          handle: emitter,
          transform: EngineSpace::mirror_transform(place.transform),
          velocity: EngineSpace::mirror(effect.velocity),
        });
      }
    }
  }

  /// Plays `particles` at an emitter of their own at `place`; nothing plays without a library or when it lacks them.
  fn play(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    systems: &mut HostEffectSystems<'_>,
    particles: &Arc<str>,
    place: &AnchorPlace,
  ) -> Option<ProxyHandle<RenderEmitter>> {
    let library: &ParticleLibrary = systems.library?;

    if library.get_effect(particles).is_none() && library.get_group(particles).is_none() {
      if self.unknown.insert(Arc::clone(particles)) {
        log::warn!("A host's effect plays '{particles}', which no effect or group is");
      }

      return None;
    }

    let emitter: ProxyHandle<RenderEmitter> = systems.emitters.allocate();

    self.played = self.played.wrapping_add(1);
    updates.push(RenderSceneUpdate::AddEmitter {
      handle: emitter,
      transform: EngineSpace::mirror_transform(place.transform),
      seed: FIRST_EFFECT_SEED.wrapping_add(self.played),
      is_first_person: place.is_first_person,
    });
    updates.push(RenderSceneUpdate::PlayEffect {
      handle: emitter,
      effect: PlacedEffect::Idle,
      name: particles.to_string(),
    });

    Some(emitter)
  }

  /// Places each of `lights` where its anchor is shown, and removes the earlier lights that are not among them.
  fn stand(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    handles: &mut ProxyAllocator<RenderPlacedLight>,
    lights: &[WorldHostLight],
    places: &mut AnchorPlaces<'_>,
  ) {
    self.standing.clear();

    for light in lights {
      let Some(AnchorPlace { shown, .. }) = places.find(&light.anchor) else {
        continue;
      };
      let handle: ProxyHandle<RenderPlacedLight> = match self.lights.remove(&light.key) {
        Some(handle) => handle,
        None => handles.allocate(),
      };

      updates.push(RenderSceneUpdate::SetLight {
        handle,
        light: Self::describe(light, shown),
      });
      self.standing.insert(light.key, handle);
    }

    for (_, handle) in self.lights.drain() {
      handles.free(handle);
      updates.push(RenderSceneUpdate::RemoveLight(handle));
    }

    std::mem::swap(&mut self.lights, &mut self.standing);
  }

  /// Creates the scene light of a host's light at `position`: a point light without animation.
  fn describe(light: &WorldHostLight, position: Vec3) -> LightDescription {
    LightDescription {
      kind: LightKind::Point,
      position: Vector3d::from(position),
      direction: Vector3d::new(0.0, 0.0, 1.0),
      right: Vector3d::new(1.0, 0.0, 0.0),
      color: light.color.to_array(),
      range: light.range,
      range_jitter: 0.0,
      cone: 0.0,
      near: 0.0,
      projector: None,
      animator: None,
      animator_scale: 0.0,
      is_shadowed: light.is_shadowed,
      source: light.source.clone(),
      volumetric: None,
    }
  }
}
