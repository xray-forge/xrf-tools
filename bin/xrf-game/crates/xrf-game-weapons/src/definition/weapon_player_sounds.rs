use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::weapon_kind::WeaponKind;
use crate::definition::weapon_sound_layer::WeaponSoundLayer;
use crate::definition::weapon_sound_line::WeaponSoundLine;
use crate::event::weapon_event_kind::WeaponEventKind;

/// What a weapon sounds like in the player's own hands, each in place of what everyone else's sounds like.
#[derive(Clone, Debug, Default, Definition, PartialEq, Serialize)]
pub struct WeaponPlayerSounds {
  /// Drawing it.
  pub draw: Vec<WeaponSoundLayer>,
  /// Putting it away.
  pub holster: Vec<WeaponSoundLayer>,
  /// The first shot of a trigger pull; `shot` where left out.
  pub first_shot: Vec<WeaponSoundLayer>,
  /// A shot.
  pub shot: Vec<WeaponSoundLayer>,
  /// The shot that jams it; as any other where left out.
  pub misfired_shot: Vec<WeaponSoundLayer>,
  /// The trigger pulled with nothing loaded.
  pub empty_click: Vec<WeaponSoundLayer>,
  /// The trigger pulled while it is jammed.
  pub jammed_click: Vec<WeaponSoundLayer>,
  /// Reloading.
  pub reload: Vec<WeaponSoundLayer>,
  /// Reloading with nothing loaded; `reload` where left out.
  pub reload_empty: Vec<WeaponSoundLayer>,
  /// Clearing a jam; `reload` where left out.
  pub reload_jammed: Vec<WeaponSoundLayer>,
}

impl WeaponPlayerSounds {
  /// Returns what `event` of a weapon of class `kind` may play, the first given winning; none for what the player hears
  /// as everyone does.
  pub(crate) fn list_for(&self, event: WeaponEventKind, kind: WeaponKind) -> Vec<&[WeaponSoundLayer]> {
    match event {
      WeaponEventKind::Show => vec![&self.draw],
      WeaponEventKind::Hide => vec![&self.holster],
      WeaponEventKind::Shot { is_first, is_misfired } => [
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
      // xray16: `CWeaponBM16::PlayReloadSound` has no line of the actor's.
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

  /// Returns the layers of every event, by its field of a weapon's `sounds`.
  pub(crate) fn list_lines(&self) -> impl Iterator<Item = WeaponSoundLine<'_>> {
    [
      ("player.draw", &self.draw),
      ("player.holster", &self.holster),
      ("player.first_shot", &self.first_shot),
      ("player.shot", &self.shot),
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
