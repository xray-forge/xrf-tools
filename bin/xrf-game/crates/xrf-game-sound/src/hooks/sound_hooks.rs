use std::sync::Arc;

use xrf_game_contract::SoundCue;
use xrf_game_hooks::{Hook, HookKind, HookListing};

use crate::contact::material_contact::MaterialContact;
use crate::contact::material_contact_kind::MaterialContactKind;

/// Modifier that takes a contact and its default cues and returns the cues to play, none for silence.
pub type SoundCueModifier = dyn Fn(&MaterialContact, Vec<SoundCue>) -> Vec<SoundCue> + Send + Sync;

/// Hooks for the sounds of contacts with materials, which keep the game's cues until a script replaces them.
#[derive(Clone, Debug)]
pub struct SoundHooks {
  /// Sounds of a footstep, which a script's `CActor__FootstepCallback` may refuse for the actor.
  pub footstep: Hook<SoundCueModifier>,
  /// Sounds of a jump, which X-Ray leaves to scripts of `CActor_on_jump`.
  pub jump: Hook<SoundCueModifier>,
  /// Sounds of a landing, which X-Ray leaves to scripts of `CActor_on_land`.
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
  /// Returns the hook for the cues of `kind`.
  pub fn get(&self, kind: MaterialContactKind) -> &Hook<SoundCueModifier> {
    match kind {
      MaterialContactKind::Step { .. } => &self.footstep,
      MaterialContactKind::Jump => &self.jump,
      MaterialContactKind::Landing { .. } => &self.landing,
    }
  }

  /// Lists every hook with its kind and whether it has its default.
  pub fn list(&self) -> Vec<HookListing> {
    let Self {
      footstep,
      jump,
      landing,
    } = self;

    vec![footstep.get_listing(), jump.get_listing(), landing.get_listing()]
  }
}
