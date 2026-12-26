use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::weapon_kind::WeaponKind;
use crate::definition::weapon_player_sounds::WeaponPlayerSounds;
use crate::definition::weapon_sound_layer::WeaponSoundLayer;
use crate::definition::weapon_sound_line::WeaponSoundLine;
use crate::event::weapon_event_kind::WeaponEventKind;

/// What a weapon sounds like, each a list of layers that all play at once. What is left out is silent.
#[derive(Clone, Debug, Default, Definition, PartialEq, Serialize)]
pub struct WeaponSounds {
  /// Drawing it.
  pub draw: Vec<WeaponSoundLayer>,
  /// Putting it away.
  pub holster: Vec<WeaponSoundLayer>,
  /// A shot.
  pub shot: Vec<WeaponSoundLayer>,
  /// The shot that jams it; `shot` where left out.
  pub misfired_shot: Vec<WeaponSoundLayer>,
  /// The trigger pulled with nothing loaded.
  pub empty_click: Vec<WeaponSoundLayer>,
  /// The trigger pulled while it is jammed; `empty_click` where left out.
  pub jammed_click: Vec<WeaponSoundLayer>,
  /// Reloading; both barrels of a double barrel.
  pub reload: Vec<WeaponSoundLayer>,
  /// Reloading with nothing loaded; `reload` where left out.
  pub reload_empty: Vec<WeaponSoundLayer>,
  /// Clearing a jam; `reload` where left out.
  pub reload_jammed: Vec<WeaponSoundLayer>,
  /// Loading one barrel of a double barrel.
  pub reload_1: Vec<WeaponSoundLayer>,
  /// Switching the fire mode.
  pub switch_mode: Vec<WeaponSoundLayer>,
  /// Opening a shotgun loaded a round at a time.
  pub open: Vec<WeaponSoundLayer>,
  /// Loading one round of such a shotgun.
  pub add_cartridge: Vec<WeaponSoundLayer>,
  /// Closing such a shotgun.
  pub close: Vec<WeaponSoundLayer>,
  /// Closing one that was opened empty; `close` where left out.
  pub close_empty: Vec<WeaponSoundLayer>,
  /// What differs in the player's own hands.
  pub player: WeaponPlayerSounds,
}

impl WeaponSounds {
  /// Returns the layers `event` of a weapon of class `kind` plays, the player's own first where `is_player` holds it;
  /// none where it is silent. xray16: `PlaySoundShot`, `PlayReloadSound`, `OnEmptyClick`, `switch2_Showing`,
  /// `switch2_Hiding`, `OnNextFireMode` and the shotgun's reload stages.
  pub(crate) fn find_played(&self, event: WeaponEventKind, kind: WeaponKind, is_player: bool) -> &[WeaponSoundLayer] {
    is_player
      .then(|| self.player.list_for(event, kind))
      .into_iter()
      .flatten()
      .chain(self.list_for(event, kind))
      .find(|layers| !layers.is_empty())
      .unwrap_or_default()
  }

  /// Returns the layers of every event given, the player's own included, by its field.
  pub(crate) fn list_lines(&self) -> impl Iterator<Item = WeaponSoundLine<'_>> {
    [
      ("draw", &self.draw),
      ("holster", &self.holster),
      ("shot", &self.shot),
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

  /// Returns what `event` of a weapon of class `kind` may play in anyone's hands, the first given winning.
  fn list_for(&self, event: WeaponEventKind, kind: WeaponKind) -> Vec<&[WeaponSoundLayer]> {
    match event {
      WeaponEventKind::Show => vec![&self.draw],
      WeaponEventKind::Hide => vec![&self.holster],
      WeaponEventKind::Shot { is_misfired: true, .. } => vec![&self.misfired_shot, &self.shot],
      WeaponEventKind::Shot { .. } => vec![&self.shot],
      WeaponEventKind::EmptyClick { is_misfired: true } => vec![&self.jammed_click, &self.empty_click],
      WeaponEventKind::EmptyClick { is_misfired: false } => vec![&self.empty_click],
      // xray16: `CWeaponBM16::PlayReloadSound` has no empty or misfire line.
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
