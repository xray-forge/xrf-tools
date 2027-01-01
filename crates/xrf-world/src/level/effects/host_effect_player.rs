use std::sync::Arc;
use std::time::Duration;

use xrf_collections::{HashMap, HashSet};
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{EngineSpace, RenderPlacedLight, RenderSceneUpdate};
use xrf_renderer_core::ProxyHandle;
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
use crate::level::lights::level_lights::LevelLights;
use crate::level::particles::particle_emitter::ParticleEmitter;
use crate::level::particles::particle_simulation::ParticleSimulation;
use crate::level::particles::particle_stop::ParticleStop;
use crate::level::particles::placed_effect::PlacedEffect;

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
  sustained: HashMap<WorldEffectKey, Option<ProxyHandle<ParticleEmitter>>>,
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

  /// Plays the effects of `hosted` at engine time `now`, and places its lights.
  ///
  /// An effect starts, and a light exists, only when `places` finds its anchor.
  pub(crate) fn advance(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    HostEffectSystems {
      simulation,
      is_particle_drawn,
      lights,
    }: HostEffectSystems<'_>,
    hosted: HostedEffects<'_>,
    places: &mut AnchorPlaces<'_>,
    now: Duration,
  ) {
    if let Some(simulation) = simulation {
      if hosted.is_restart {
        self.release(simulation);
      }

      self.follow(simulation, places);
      self.end_unlisted(simulation, hosted.sustained);

      if is_particle_drawn {
        for effect in hosted.effects {
          self.start(simulation, effect, places, now);
        }

        self.sustain(simulation, hosted.sustained, places, now);
      }
    }

    self.stand(updates, lights, hosted.lights, places);
  }

  /// Removes every playing effect and its particles; the lights stay.
  pub(crate) fn release(&mut self, simulation: &mut ParticleSimulation) {
    let playing = self.playing.drain(..).map(|effect| effect.emitter);

    for emitter in playing.chain(self.sustained.drain().filter_map(|(_, emitter)| emitter)) {
      simulation.remove_emitter(emitter);
    }
  }

  /// Removes the effects played once whose particles died, and moves those that follow their anchors.
  fn follow(&mut self, simulation: &mut ParticleSimulation, places: &mut AnchorPlaces<'_>) {
    self.playing.retain(|effect| {
      let is_finished: bool = simulation.is_finished(effect.emitter);

      if is_finished {
        simulation.remove_emitter(effect.emitter);
      }

      !is_finished
    });

    for effect in &self.playing {
      if let Some(place) = effect.following.as_ref().and_then(|anchor| places.find(anchor)) {
        simulation.move_emitter(
          effect.emitter,
          EngineSpace::mirror_transform(place.transform),
          Vec3::ZERO,
        );
      }
    }
  }

  /// Stops the sustained effects that are not among `sustained` any more, and removes those whose particles died.
  fn end_unlisted(&mut self, simulation: &mut ParticleSimulation, sustained: &[WorldHostSustainedEffect]) {
    let listed: HashSet<WorldEffectKey> = sustained.iter().map(|effect| effect.key).collect();

    for (_, emitter) in self.sustained.extract_if(|key, _| !listed.contains(key)) {
      if let Some(emitter) = emitter {
        simulation.stop(emitter, PlacedEffect::Idle, ParticleStop::Deferred);
        self.playing.push(PlayingHostEffect {
          emitter,
          following: None,
        });
      }
    }

    for playing in self.sustained.values_mut() {
      if let Some(emitter) = playing.take_if(|emitter| simulation.is_finished(*emitter)) {
        simulation.remove_emitter(emitter);
      }
    }
  }

  /// Plays `effect` once at its anchor.
  fn start(
    &mut self,
    simulation: &mut ParticleSimulation,
    effect: &WorldHostEffect,
    places: &mut AnchorPlaces<'_>,
    now: Duration,
  ) {
    if let Some(place) = places.find(&effect.anchor)
      && let Some(emitter) = self.play(simulation, &effect.particles, &place, now)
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

  /// Starts the effects new in `sustained`, and moves all of them with their anchors.
  ///
  /// One whose anchor is not found stays where it was.
  fn sustain(
    &mut self,
    simulation: &mut ParticleSimulation,
    sustained: &[WorldHostSustainedEffect],
    places: &mut AnchorPlaces<'_>,
    now: Duration,
  ) {
    for effect in sustained {
      let Some(place) = places.find(&effect.anchor) else {
        continue;
      };
      let emitter: Option<ProxyHandle<ParticleEmitter>> = match self.sustained.get(&effect.key) {
        Some(emitter) => *emitter,
        None => {
          let emitter: Option<ProxyHandle<ParticleEmitter>> = self.play(simulation, &effect.particles, &place, now);

          self.sustained.insert(effect.key, emitter);

          emitter
        }
      };

      if let Some(emitter) = emitter {
        simulation.move_emitter(
          emitter,
          EngineSpace::mirror_transform(place.transform),
          EngineSpace::mirror(effect.velocity),
        );
      }
    }
  }

  /// Plays `particles` at an emitter of their own at `place`; nothing plays when no effect or group is named so.
  fn play(
    &mut self,
    simulation: &mut ParticleSimulation,
    particles: &Arc<str>,
    place: &AnchorPlace,
    now: Duration,
  ) -> Option<ProxyHandle<ParticleEmitter>> {
    if !simulation.is_known(particles) {
      if self.unknown.insert(Arc::clone(particles)) {
        log::warn!("A host's effect plays '{particles}', which no effect or group is");
      }

      return None;
    }

    self.played = self.played.wrapping_add(1);

    let emitter: ProxyHandle<ParticleEmitter> = simulation.add_emitter(
      EngineSpace::mirror_transform(place.transform),
      FIRST_EFFECT_SEED.wrapping_add(self.played),
      place.is_first_person,
    );

    simulation.play(emitter, PlacedEffect::Idle, particles, now);

    Some(emitter)
  }

  /// Places each of the `hosted` lights where its anchor is shown, and removes the earlier lights that are not among
  /// them.
  fn stand(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    lights: &mut LevelLights,
    hosted: &[WorldHostLight],
    places: &mut AnchorPlaces<'_>,
  ) {
    self.standing.clear();

    for light in hosted {
      let Some(AnchorPlace { shown, .. }) = places.find(&light.anchor) else {
        continue;
      };
      let handle: ProxyHandle<RenderPlacedLight> = match self.lights.remove(&light.key) {
        Some(handle) => handle,
        None => lights.allocate(),
      };

      lights.place(updates, handle, Self::describe(light, shown));
      self.standing.insert(light.key, handle);
    }

    for (_, handle) in self.lights.drain() {
      lights.remove(updates, handle);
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
