use std::sync::Arc;

use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{PlacedEffect, RenderEmitter, RenderSceneUpdate};
use xrf_renderer_core::ProxyHandle;

use crate::host::particle::world_particle_source::WorldParticleSource;

/// Placement of a level's particles: its emitter, source and place this frame, the effects the scene is playing there,
/// and whether a campfire was lit when last placed.
pub(crate) struct PlacedEmitter {
  pub handle: ProxyHandle<RenderEmitter>,
  /// Particle source, shared so a frame can read it while posting.
  pub source: Arc<WorldParticleSource>,
  pub transform: Mat4,
  /// Object motion that moves the placement's zone each frame.
  pub motion: Option<String>,
  pub campfire_lit: Option<bool>,
  /// Whether the scene plays each effect here: started and not stopped yet.
  played: [bool; PlacedEffect::COUNT],
}

impl PlacedEmitter {
  pub(crate) fn new(
    handle: ProxyHandle<RenderEmitter>,
    source: WorldParticleSource,
    transform: Mat4,
    motion: Option<String>,
  ) -> Self {
    Self {
      handle,
      source: Arc::new(source),
      transform,
      motion,
      campfire_lit: None,
      played: [false; PlacedEffect::COUNT],
    }
  }

  /// Tells the scene to play an effect here unless it already does, as a zone creates its idle object only once.
  pub(crate) fn play(&mut self, updates: &mut Vec<RenderSceneUpdate>, effect: PlacedEffect, name: &str) {
    if !std::mem::replace(&mut self.played[effect.get_index()], true) {
      updates.push(RenderSceneUpdate::PlayEffect {
        handle: self.handle,
        effect,
        name: name.to_owned(),
      });
    }
  }

  /// Tells the scene to stop an effect at once and remove its particles: `Stop(FALSE)`, then `Destroy`.
  pub(crate) fn stop(&mut self, updates: &mut Vec<RenderSceneUpdate>, effect: PlacedEffect) {
    if std::mem::replace(&mut self.played[effect.get_index()], false) {
      updates.push(RenderSceneUpdate::StopEffect {
        handle: self.handle,
        effect,
        is_deferred: false,
      });
    }
  }

  /// Tells the scene to move an effect's sources at `velocity` in place, as `CZoneCampfire::shedule_Update` moves its
  /// idle particles by the wind.
  pub(crate) fn carry(&self, updates: &mut Vec<RenderSceneUpdate>, effect: PlacedEffect, velocity: Vec3) {
    if self.played[effect.get_index()] {
      updates.push(RenderSceneUpdate::CarryEffect {
        handle: self.handle,
        effect,
        velocity,
      });
    }
  }

  /// Moves the placement and everything playing at it, with the sources taking on `velocity` (`CCustomZone::OnMove`,
  /// `UpdateParent`).
  pub(crate) fn move_to(&mut self, updates: &mut Vec<RenderSceneUpdate>, transform: Mat4, velocity: Vec3) {
    self.transform = transform;
    updates.push(RenderSceneUpdate::MoveEmitter {
      handle: self.handle,
      transform,
      velocity,
    });
  }
}
