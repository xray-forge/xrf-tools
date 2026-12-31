use serde::Serialize;
use xrf_game_contract::SoundDefinitionKind;
use xrf_game_definition::{Definition, DefinitionReference};

use crate::event::weapon_event_kind::WeaponEventKind;

/// Sounds of a weapon in the player's own hands. Each replaces the sound that everyone else's weapon makes.
#[derive(Clone, Debug, Default, Definition, Eq, PartialEq, Serialize)]
pub struct WeaponPlayerSounds {
  /// Drawing the weapon.
  pub draw: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Putting the weapon away.
  pub holster: Option<DefinitionReference<SoundDefinitionKind>>,
  /// First shot of a trigger pull. Defaults to `shot`.
  pub first_shot: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Shot.
  pub shot: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Suppressed shot.
  pub suppressed_shot: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Shot that jams the weapon. Defaults to the sound of any other shot.
  pub misfired_shot: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Trigger pulled with nothing loaded.
  pub empty_click: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Trigger pulled while the weapon is jammed.
  pub jammed_click: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Reloading.
  pub reload: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Reloading with nothing loaded. Defaults to `reload`.
  pub reload_empty: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Clearing a jam. Defaults to `reload`.
  pub reload_jammed: Option<DefinitionReference<SoundDefinitionKind>>,
}

impl WeaponPlayerSounds {
  /// Returns the sounds that `event` may play. The first that is set plays.
  ///
  /// Returns none for an event the player hears as everyone does, as a reload of one round is unless it clears a
  /// jam.
  pub(crate) fn list_for(&self, event: WeaponEventKind) -> Vec<&Option<DefinitionReference<SoundDefinitionKind>>> {
    match event {
      WeaponEventKind::Show => vec![&self.draw],
      WeaponEventKind::Hide => vec![&self.holster],
      WeaponEventKind::Shot {
        is_first, is_misfired, ..
      } => [
        is_misfired.then_some(&self.misfired_shot),
        is_first.then_some(&self.first_shot),
        Some(&self.shot),
      ]
      .into_iter()
      .flatten()
      .collect(),
      WeaponEventKind::EmptyClick { is_misfired: true } => vec![&self.jammed_click],
      WeaponEventKind::EmptyClick { is_misfired: false } => vec![&self.empty_click],
      WeaponEventKind::Reload {
        is_single: true,
        is_misfired: false,
        ..
      } => Vec::new(),
      WeaponEventKind::Reload { is_misfired: true, .. } => vec![&self.reload_jammed, &self.reload],
      WeaponEventKind::Reload { is_empty: true, .. } => vec![&self.reload_empty, &self.reload],
      WeaponEventKind::Reload { .. } => vec![&self.reload],
      WeaponEventKind::SwitchMode
      | WeaponEventKind::SwitchAttack
      | WeaponEventKind::Open
      | WeaponEventKind::AddCartridge
      | WeaponEventKind::Close { .. }
      | WeaponEventKind::ThrowStart
      | WeaponEventKind::Strike => Vec::new(),
    }
  }

  /// Returns the sounds of every event.
  pub(crate) fn list(&self) -> impl Iterator<Item = &DefinitionReference<SoundDefinitionKind>> {
    let Self {
      draw,
      holster,
      first_shot,
      shot,
      suppressed_shot,
      misfired_shot,
      empty_click,
      jammed_click,
      reload,
      reload_empty,
      reload_jammed,
    } = self;

    [
      draw,
      holster,
      first_shot,
      shot,
      suppressed_shot,
      misfired_shot,
      empty_click,
      jammed_click,
      reload,
      reload_empty,
      reload_jammed,
    ]
    .into_iter()
    .flatten()
  }
}
