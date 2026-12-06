use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_hooks::{HookKind, HookPoint, HookRegistry};

use crate::contact::material_contact::MaterialContact;
use crate::cue::sound_cue::SoundCue;

/// Sound cue modifier: given a contact and the cues the game chose for it, returns those to play; an empty list is
/// silence.
pub type SoundCueModifier = dyn Fn(&MaterialContact, Vec<SoundCue>) -> Vec<SoundCue> + Send + Sync;

/// Hook points deciding the sounds of objects meeting materials, registered with defaults that keep the game's choice.
pub struct SoundHooks;

impl SoundHooks {
  /// A footstep's sounds, as monolith's `CActor__FootstepCallback` may refuse the actor's.
  pub const FOOTSTEP: HookPoint<SoundCueModifier> = HookPoint::new("sound.footstep", HookKind::Modifier);

  /// A jump's sounds, which X-Ray leaves to `CActor_on_jump`'s scripts.
  pub const JUMP: HookPoint<SoundCueModifier> = HookPoint::new("sound.jump", HookKind::Modifier);

  /// A landing's sounds, which X-Ray leaves to `CActor_on_land`'s scripts.
  pub const LANDING: HookPoint<SoundCueModifier> = HookPoint::new("sound.landing", HookKind::Modifier);

  /// Registers the points with defaults keeping the chosen cues.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when a point is already registered.
  pub fn register(hooks: &mut HookRegistry) -> XrfResult<()> {
    for point in [Self::FOOTSTEP, Self::JUMP, Self::LANDING] {
      hooks.register(
        &point,
        Arc::new(|_: &MaterialContact, cues: Vec<SoundCue>| cues) as Arc<SoundCueModifier>,
      )?;
    }

    Ok(())
  }

  /// Creates a registry with only these points, for tests and tools.
  ///
  /// # Errors
  ///
  /// Returns an invalid error on a duplicate point, which a fresh registry never has.
  pub fn of_defaults() -> XrfResult<HookRegistry> {
    let mut hooks: HookRegistry = HookRegistry::default();

    Self::register(&mut hooks)?;

    Ok(hooks)
  }
}
