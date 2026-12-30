use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::weapon_kind::WeaponKind;
use crate::definition::weapon_player_sounds::WeaponPlayerSounds;
use crate::definition::weapon_sound_layer::WeaponSoundLayer;
use crate::definition::weapon_sound_line::WeaponSoundLine;
use crate::event::weapon_event_kind::WeaponEventKind;

/// Sounds of a weapon. All layers of a list play at once. An event without layers is silent.
#[derive(Clone, Debug, Default, Definition, PartialEq, Serialize)]
pub struct WeaponSounds {
  /// Drawing the weapon.
  pub draw: Vec<WeaponSoundLayer>,
  /// Putting the weapon away.
  pub holster: Vec<WeaponSoundLayer>,
  /// Shot.
  pub shot: Vec<WeaponSoundLayer>,
  /// Suppressed shot. Defaults to the sound of any other shot.
  pub suppressed_shot: Vec<WeaponSoundLayer>,
  /// Shot that jams the weapon. Defaults to `shot`.
  pub misfired_shot: Vec<WeaponSoundLayer>,
  /// Trigger pulled with nothing loaded.
  pub empty_click: Vec<WeaponSoundLayer>,
  /// Trigger pulled while the weapon is jammed. Defaults to `empty_click`.
  pub jammed_click: Vec<WeaponSoundLayer>,
  /// Reloading, for a double barrel both barrels.
  pub reload: Vec<WeaponSoundLayer>,
  /// Reloading with nothing loaded. Defaults to `reload`.
  pub reload_empty: Vec<WeaponSoundLayer>,
  /// Clearing a jam. Defaults to `reload`.
  pub reload_jammed: Vec<WeaponSoundLayer>,
  /// Loading one barrel of a double barrel.
  pub reload_1: Vec<WeaponSoundLayer>,
  /// Switching the fire mode.
  pub switch_mode: Vec<WeaponSoundLayer>,
  /// Opening a shotgun that loads one round at a time.
  pub open: Vec<WeaponSoundLayer>,
  /// Loading one round of a shotgun that loads one round at a time.
  pub add_cartridge: Vec<WeaponSoundLayer>,
  /// Closing a shotgun that loads one round at a time.
  pub close: Vec<WeaponSoundLayer>,
  /// Closing a shotgun that was opened empty. Defaults to `close`.
  pub close_empty: Vec<WeaponSoundLayer>,
  /// Sounds that differ in the player's own hands.
  pub player: WeaponPlayerSounds,
}

impl WeaponSounds {
  /// Returns the layers that `event` of a weapon of class `kind` plays, or none where the weapon is silent. The
  /// player's own sounds come first where `is_player` is set.
  ///
  /// A suppressed shot plays as any other only where the weapon has no sound for it.
  ///
  /// xray16: `PlaySoundShot`, `PlayReloadSound`, `OnEmptyClick`, `switch2_Showing`, `switch2_Hiding`, `OnNextFireMode`
  /// and the shotgun's reload stages.
  pub(crate) fn find_played(&self, event: WeaponEventKind, kind: WeaponKind, is_player: bool) -> &[WeaponSoundLayer] {
    let suppressed: [Option<&Vec<WeaponSoundLayer>>; 2] = if matches!(
      event,
      WeaponEventKind::Shot {
        is_suppressed: true,
        ..
      }
    ) {
      [
        is_player.then_some(&self.player.suppressed_shot),
        Some(&self.suppressed_shot),
      ]
    } else {
      [None, None]
    };

    suppressed
      .into_iter()
      .flatten()
      .map(Vec::as_slice)
      .chain(
        is_player
          .then(|| self.player.list_for(event, kind))
          .into_iter()
          .flatten(),
      )
      .chain(self.list_for(event, kind))
      .find(|layers| !layers.is_empty())
      .unwrap_or_default()
  }

  /// Returns the layers of every event, the player's own included, with their field.
  pub(crate) fn list_lines(&self) -> impl Iterator<Item = WeaponSoundLine<'_>> {
    [
      ("draw", &self.draw),
      ("holster", &self.holster),
      ("shot", &self.shot),
      ("suppressed_shot", &self.suppressed_shot),
      ("misfired_shot", &self.misfired_shot),
      ("empty_click", &self.empty_click),
      ("jammed_click", &self.jammed_click),
      ("reload", &self.reload),
      ("reload_empty", &self.reload_empty),
      ("reload_jammed", &self.reload_jammed),
      ("reload_1", &self.reload_1),
      ("switch_mode", &self.switch_mode),
      ("open", &self.open),
      ("add_cartridge", &self.add_cartridge),
      ("close", &self.close),
      ("close_empty", &self.close_empty),
    ]
    .into_iter()
    .map(|(field, layers)| WeaponSoundLine { field, layers })
    .chain(self.player.list_lines())
  }

  /// Returns the layers that `event` of a weapon of class `kind` may play in anyone's hands. The first list with layers
  /// wins.
  fn list_for(&self, event: WeaponEventKind, kind: WeaponKind) -> Vec<&[WeaponSoundLayer]> {
    match event {
      WeaponEventKind::Show => vec![&self.draw],
      WeaponEventKind::Hide => vec![&self.holster],
      WeaponEventKind::Shot { is_misfired: true, .. } => vec![&self.misfired_shot, &self.shot],
      WeaponEventKind::Shot { .. } => vec![&self.shot],
      WeaponEventKind::EmptyClick { is_misfired: true } => vec![&self.jammed_click, &self.empty_click],
      WeaponEventKind::EmptyClick { is_misfired: false } => vec![&self.empty_click],
      // X-Ray's `CWeaponBM16::PlayReloadSound` plays no separate sound for an empty or jammed weapon.
      WeaponEventKind::Reload { is_single: true, .. } if kind == WeaponKind::DoubleBarrel => vec![&self.reload_1],
      WeaponEventKind::Reload { .. } if kind == WeaponKind::DoubleBarrel => vec![&self.reload],
      WeaponEventKind::Reload { is_misfired: true, .. } => vec![&self.reload_jammed, &self.reload],
      WeaponEventKind::Reload { is_empty: true, .. } => vec![&self.reload_empty, &self.reload],
      WeaponEventKind::Reload { .. } => vec![&self.reload],
      WeaponEventKind::SwitchMode => vec![&self.switch_mode],
      WeaponEventKind::Open => vec![&self.open],
      WeaponEventKind::AddCartridge => vec![&self.add_cartridge],
      WeaponEventKind::Close { is_empty: true } => vec![&self.close_empty, &self.close],
      WeaponEventKind::Close { is_empty: false } => vec![&self.close],
    }
  }
}
