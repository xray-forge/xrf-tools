use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_particles::ParticleLibrary;
use xrf_renderer::{EngineSpace, ParticleEmitterProxy, PlacedEffect, PlacedLightProxy, RenderSceneUpdate};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_visual::{LightDescription, LightKind, LightSource};

use crate::host::object::world_host_effect::WorldHostEffect;
use crate::host::object::world_host_light::WorldHostLight;
use crate::level::effects::socket_effect::SocketEffect;
use crate::level::effects::socket_places::SocketPlaces;

/// The seeds the effects sockets start take, one after another, clear of the placed systems' and the ambient effects'.
const FIRST_EFFECT_SEED: i32 = 1 << 25;

/// What a host plays at its objects' sockets, as a weapon plays its shot at its fire point: each effect started once at
/// an emitter of its own, placed in engine space where particles run, moved with its socket while it follows one and
/// let go once its particles have died; and each
/// light placed in the scene every frame its host stands it, taken out the first frame it does not.
pub(crate) struct SocketEffects {
  playing: Vec<SocketEffect>,
  /// The placed lights standing, by their host's keys, and the buffer the next frame's are gathered in.
  lights: HashMap<u64, ProxyHandle<PlacedLightProxy>>,
  standing: HashMap<u64, ProxyHandle<PlacedLightProxy>>,
  light_handles: ProxyAllocator<PlacedLightProxy>,
  played: i32,
  /// The effects found in no library, each told once.
  unknown: HashSet<Arc<str>>,
}

impl SocketEffects {
  pub(crate) fn new() -> Self {
    Self {
      playing: Vec::new(),
      lights: HashMap::new(),
      standing: HashMap::new(),
      light_handles: ProxyAllocator::new(),
      played: 0,
      unknown: HashSet::new(),
    }
  }

  /// Lets go the effects whose particles died among `finished`, moves those following their sockets, starts the
  /// effects `started` names where their sockets stand, and stands `lights` there. Effects start only where `library`
  /// is given, the particles read and drawn; one at a socket standing nowhere starts nothing, and such a light goes.
  pub(crate) fn advance(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    (emitters, finished, library): (
      &mut ProxyAllocator<ParticleEmitterProxy>,
      &[ProxyHandle<ParticleEmitterProxy>],
      Option<&ParticleLibrary>,
    ),
    (started, lights, places): (&[WorldHostEffect], &[WorldHostLight], &mut SocketPlaces<'_>),
  ) {
    self.playing.retain(|effect| {
      let is_finished: bool = finished.contains(&effect.emitter);

      if is_finished {
        emitters.free(effect.emitter);
        updates.push(RenderSceneUpdate::RemoveEmitter(effect.emitter));
      }

      !is_finished
    });

    for effect in &self.playing {
      if let Some(transform) = effect.following.as_ref().and_then(|socket| places.find(socket)) {
        updates.push(RenderSceneUpdate::MoveEmitter {
          handle: effect.emitter,
          transform: EngineSpace::mirror_transform(transform),
          velocity: Vec3::ZERO,
        });
      }
    }

    if let Some(library) = library {
      for effect in started {
        self.start(updates, (emitters, library), (effect, places));
      }
    }

    self.stand(updates, lights, places);
  }

  /// Takes every effect playing out of the scene, its particles with it; the lights stay.
  pub(crate) fn release(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    emitters: &mut ProxyAllocator<ParticleEmitterProxy>,
  ) {
    for effect in self.playing.drain(..) {
      emitters.free(effect.emitter);
      updates.push(RenderSceneUpdate::RemoveEmitter(effect.emitter));
    }
  }

  /// Plays `effect` at an emitter of its own where its socket stands; an effect the library lacks plays nothing.
  fn start(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    (emitters, library): (&mut ProxyAllocator<ParticleEmitterProxy>, &ParticleLibrary),
    (effect, places): (&WorldHostEffect, &mut SocketPlaces<'_>),
  ) {
    if library.get_effect(&effect.particles).is_none() && library.get_group(&effect.particles).is_none() {
      if self.unknown.insert(Arc::clone(&effect.particles)) {
        log::warn!(
          "A socket effect plays '{}', which no effect or group is",
          effect.particles
        );
      }

      return;
    }

    let Some(transform) = places.find(&effect.socket) else {
      return;
    };
    let emitter: ProxyHandle<ParticleEmitterProxy> = emitters.allocate();

    self.played = self.played.wrapping_add(1);
    updates.push(RenderSceneUpdate::AddEmitter {
      handle: emitter,
      transform: EngineSpace::mirror_transform(transform),
      seed: FIRST_EFFECT_SEED.wrapping_add(self.played),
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

  /// Places each of `lights` where its socket stands, and takes out each light standing before that is not among them.
  fn stand(&mut self, updates: &mut Vec<RenderSceneUpdate>, lights: &[WorldHostLight], places: &mut SocketPlaces<'_>) {
    self.standing.clear();

    for light in lights {
      let Some(transform) = places.find(&light.socket) else {
        continue;
      };
      let handle: ProxyHandle<PlacedLightProxy> = match self.lights.remove(&light.key) {
        Some(handle) => handle,
        None => self.light_handles.allocate(),
      };

      updates.push(RenderSceneUpdate::SetLight {
        handle,
        light: Self::describe(light, transform.w_axis.truncate()),
      });
      self.standing.insert(light.key, handle);
    }

    for (_, handle) in self.lights.drain() {
      self.light_handles.free(handle);
      updates.push(RenderSceneUpdate::RemoveLight(handle));
    }

    std::mem::swap(&mut self.lights, &mut self.standing);
  }

  /// A host's light standing at `position` as the scene lights it: a point, unshadowed, unanimated.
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
      is_shadowed: false,
      source: LightSource::Shot,
      volumetric: None,
    }
  }
}
