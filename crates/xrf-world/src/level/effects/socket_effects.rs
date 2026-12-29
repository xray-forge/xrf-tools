use std::sync::Arc;

use xrf_collections::{HashMap, HashSet};
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{EngineSpace, PlacedEffect, RenderEmitter, RenderPlacedLight, RenderSceneUpdate};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_visual::{LightDescription, LightKind, LightSource};

use crate::host::object::world_host_effect::WorldHostEffect;
use crate::host::object::world_host_socket_light::WorldHostSocketLight;
use crate::level::effects::hosted_sockets::HostedSockets;
use crate::level::effects::socket_effect::SocketEffect;
use crate::level::effects::socket_place::SocketPlace;
use crate::level::effects::socket_places::SocketPlaces;
use crate::level::effects::socket_systems::SocketSystems;

/// First seed of the socket effects' simulations, clear of the seeds of placed systems and ambient effects.
const FIRST_EFFECT_SEED: i32 = 1 << 25;

/// Effects and lights a host plays at its objects' sockets, such as a weapon's shot at its fire point.
///
/// Each effect plays once at its own emitter, placed in engine space, following its socket if asked, and is removed
/// once its particles have died. Each light exists in the scene only while its host lists it.
///
/// At a first-person socket an effect keeps its true place, since its particles are drawn through the first-person
/// lens. A light is placed where the lens shows the socket, since it lights the world around it.
pub(crate) struct SocketEffects {
  playing: Vec<SocketEffect>,
  /// Placed lights by their host's keys, and the buffer the next frame's are collected in.
  lights: HashMap<u64, ProxyHandle<RenderPlacedLight>>,
  standing: HashMap<u64, ProxyHandle<RenderPlacedLight>>,
  played: i32,
  /// Effects missing from the library, each logged once.
  unknown: HashSet<Arc<str>>,
}

impl SocketEffects {
  pub(crate) fn new() -> Self {
    Self {
      playing: Vec::new(),
      lights: HashMap::new(),
      standing: HashMap::new(),
      played: 0,
      unknown: HashSet::new(),
    }
  }

  /// Removes effects whose particles died, moves the following ones, starts the effects of `hosted`, and updates its
  /// lights.
  ///
  /// An effect starts, and a light exists, only when `places` finds the socket.
  pub(crate) fn advance(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    mut systems: SocketSystems<'_>,
    hosted: HostedSockets<'_>,
    places: &mut SocketPlaces<'_>,
  ) {
    self.playing.retain(|effect| {
      let is_finished: bool = systems.finished.contains(&effect.emitter);

      if is_finished {
        systems.emitters.free(effect.emitter);
        updates.push(RenderSceneUpdate::RemoveEmitter(effect.emitter));
      }

      !is_finished
    });

    for effect in &self.playing {
      if let Some(place) = effect.following.as_ref().and_then(|socket| places.find(socket)) {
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

    self.stand(updates, systems.light_handles, hosted.lights, places);
  }

  /// Removes every playing effect and its particles from the scene; the lights stay.
  pub(crate) fn release(&mut self, updates: &mut Vec<RenderSceneUpdate>, emitters: &mut ProxyAllocator<RenderEmitter>) {
    for effect in self.playing.drain(..) {
      emitters.free(effect.emitter);
      updates.push(RenderSceneUpdate::RemoveEmitter(effect.emitter));
    }
  }

  /// Plays `effect` at its own emitter at its socket; nothing plays without a library or when it lacks the effect.
  fn start(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    systems: &mut SocketSystems<'_>,
    effect: &WorldHostEffect,
    places: &mut SocketPlaces<'_>,
  ) {
    let Some(library) = systems.library else {
      return;
    };

    if library.get_effect(&effect.particles).is_none() && library.get_group(&effect.particles).is_none() {
      if self.unknown.insert(Arc::clone(&effect.particles)) {
        log::warn!(
          "A socket effect plays '{}', which no effect or group is",
          effect.particles
        );
      }

      return;
    }

    let Some(SocketPlace {
      transform,
      is_first_person,
      ..
    }) = places.find(&effect.socket)
    else {
      return;
    };
    let emitter: ProxyHandle<RenderEmitter> = systems.emitters.allocate();

    self.played = self.played.wrapping_add(1);
    updates.push(RenderSceneUpdate::AddEmitter {
      handle: emitter,
      transform: EngineSpace::mirror_transform(transform),
      seed: FIRST_EFFECT_SEED.wrapping_add(self.played),
      is_first_person,
    });
    updates.push(RenderSceneUpdate::PlayEffect {
      handle: emitter,
      effect: PlacedEffect::Idle,
      name: effect.particles.to_string(),
    });
    self.playing.push(SocketEffect {
      emitter,
      following: effect.is_following.then(|| effect.socket.clone()),
    });
  }

  /// Places each of `lights` where its socket is shown, and removes the earlier lights that are not among them.
  fn stand(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    handles: &mut ProxyAllocator<RenderPlacedLight>,
    lights: &[WorldHostSocketLight],
    places: &mut SocketPlaces<'_>,
  ) {
    self.standing.clear();

    for light in lights {
      let Some(SocketPlace { shown, .. }) = places.find(&light.socket) else {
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

  /// Creates the scene light of a host's light at `position`: a point light without shadow or animation.
  fn describe(light: &WorldHostSocketLight, position: Vec3) -> LightDescription {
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
      is_shadowed: false,
      source: LightSource::Shot,
      volumetric: None,
    }
  }
}
