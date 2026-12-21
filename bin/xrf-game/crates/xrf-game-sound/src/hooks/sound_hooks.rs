use std::sync::Arc;

use xrf_game_contract::SoundCue;
use xrf_game_hooks::{Hook, HookKind, HookListing};

use crate::contact::material_contact::MaterialContact;
use crate::contact::material_contact_kind::MaterialContactKind;

/// Sound cue modifier: given a contact and the cues the game chose for it, returns those to play; an empty list is
/// silence.
pub type SoundCueModifier = dyn Fn(&MaterialContact, Vec<SoundCue>) -> Vec<SoundCue> + Send + Sync;

/// Hooks deciding the sounds of objects meeting materials, each keeping the game's choice until a script replaces it.
#[derive(Clone, Debug)]
pub struct SoundHooks {
  /// A footstep's sounds, which a script's `CActor__FootstepCallback` may refuse for the actor.
  pub footstep: Hook<SoundCueModifier>,
  /// A jump's sounds, which X-Ray leaves to `CActor_on_jump`'s scripts.
  pub jump: Hook<SoundCueModifier>,
  /// A landing's sounds, which X-Ray leaves to `CActor_on_land`'s scripts.
  pub landing: Hook<SoundCueModifier>,
}

impl Default for SoundHooks {
  fn default() -> Self {
    let keep = |name: &'static str| {
      Hook::new(
        name,
        HookKind::Modifier,
        Arc::new(|_: &MaterialContact, cues: Vec<SoundCue>| cues) as Arc<SoundCueModifier>,
      )
    };

    Self {
      footstep: keep("sound.footstep"),
      jump: keep("sound.jump"),
      landing: keep("sound.landing"),
    }
  }
}

impl SoundHooks {
  /// Returns the hook deciding `kind`'s cues.
  pub fn get(&self, kind: MaterialContactKind) -> &Hook<SoundCueModifier> {
    match kind {
      MaterialContactKind::Step { .. } => &self.footstep,
      MaterialContactKind::Jump => &self.jump,
      MaterialContactKind::Landing { .. } => &self.landing,
    }
  }

  /// Lists every hook with its kind and whether it holds its default.
  pub fn list(&self) -> Vec<HookListing> {
    let Self {
      footstep,
      jump,
      landing,
    } = self;

    vec![footstep.get_listing(), jump.get_listing(), landing.get_listing()]
  }
}
