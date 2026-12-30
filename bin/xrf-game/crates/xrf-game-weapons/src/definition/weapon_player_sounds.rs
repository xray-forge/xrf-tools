use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::weapon_kind::WeaponKind;
use crate::definition::weapon_sound_layer::WeaponSoundLayer;
use crate::definition::weapon_sound_line::WeaponSoundLine;
use crate::event::weapon_event_kind::WeaponEventKind;

/// Sounds of a weapon in the player's own hands. Each replaces the sound that everyone else's weapon makes.
#[derive(Clone, Debug, Default, Definition, PartialEq, Serialize)]
pub struct WeaponPlayerSounds {
  /// Drawing the weapon.
  pub draw: Vec<WeaponSoundLayer>,
  /// Putting the weapon away.
  pub holster: Vec<WeaponSoundLayer>,
  /// First shot of a trigger pull. Defaults to `shot`.
  pub first_shot: Vec<WeaponSoundLayer>,
  /// Shot.
  pub shot: Vec<WeaponSoundLayer>,
  /// Suppressed shot.
  pub suppressed_shot: Vec<WeaponSoundLayer>,
  /// Shot that jams the weapon. Defaults to the sound of any other shot.
  pub misfired_shot: Vec<WeaponSoundLayer>,
  /// Trigger pulled with nothing loaded.
  pub empty_click: Vec<WeaponSoundLayer>,
  /// Trigger pulled while the weapon is jammed.
  pub jammed_click: Vec<WeaponSoundLayer>,
  /// Reloading.
  pub reload: Vec<WeaponSoundLayer>,
  /// Reloading with nothing loaded. Defaults to `reload`.
  pub reload_empty: Vec<WeaponSoundLayer>,
  /// Clearing a jam. Defaults to `reload`.
  pub reload_jammed: Vec<WeaponSoundLayer>,
}

impl WeaponPlayerSounds {
  /// Returns the layers that `event` of a weapon of class `kind` may play. The first list with layers wins.
  ///
  /// Returns no list for an event the player hears as everyone does.
  pub(crate) fn list_for(&self, event: WeaponEventKind, kind: WeaponKind) -> Vec<&[WeaponSoundLayer]> {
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
      .map(Vec::as_slice)
      .collect(),
      WeaponEventKind::EmptyClick { is_misfired: true } => vec![&self.jammed_click],
      WeaponEventKind::EmptyClick { is_misfired: false } => vec![&self.empty_click],
      // X-Ray's `CWeaponBM16::PlayReloadSound` plays no separate sound for the actor.
      WeaponEventKind::Reload { .. } if kind == WeaponKind::DoubleBarrel => Vec::new(),
      WeaponEventKind::Reload { is_misfired: true, .. } => vec![&self.reload_jammed, &self.reload],
      WeaponEventKind::Reload { is_empty: true, .. } => vec![&self.reload_empty, &self.reload],
      WeaponEventKind::Reload { .. } => vec![&self.reload],
      WeaponEventKind::SwitchMode
      | WeaponEventKind::Open
      | WeaponEventKind::AddCartridge
      | WeaponEventKind::Close { .. } => Vec::new(),
    }
  }

  /// Returns the layers of every event, with their field of a weapon's `sounds`.
  pub(crate) fn list_lines(&self) -> impl Iterator<Item = WeaponSoundLine<'_>> {
    [
      ("player.draw", &self.draw),
      ("player.holster", &self.holster),
      ("player.first_shot", &self.first_shot),
      ("player.shot", &self.shot),
      ("player.suppressed_shot", &self.suppressed_shot),
      ("player.misfired_shot", &self.misfired_shot),
      ("player.empty_click", &self.empty_click),
      ("player.jammed_click", &self.jammed_click),
      ("player.reload", &self.reload),
      ("player.reload_empty", &self.reload_empty),
      ("player.reload_jammed", &self.reload_jammed),
    ]
    .into_iter()
    .map(|(field, layers)| WeaponSoundLine { field, layers })
  }
}
