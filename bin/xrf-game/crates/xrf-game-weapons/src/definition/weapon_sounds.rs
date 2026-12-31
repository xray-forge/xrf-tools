use serde::Serialize;
use xrf_game_contract::SoundDefinitionKind;
use xrf_game_definition::{Definition, DefinitionReference};

use crate::definition::weapon_player_sounds::WeaponPlayerSounds;
use crate::event::weapon_event_kind::WeaponEventKind;

/// Sounds of a weapon, each a sound definition. An event without one is silent.
#[derive(Clone, Debug, Default, Definition, Eq, PartialEq, Serialize)]
pub struct WeaponSounds {
  /// Drawing the weapon.
  pub draw: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Putting the weapon away.
  pub holster: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Shot.
  pub shot: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Suppressed shot. Defaults to the sound of any other shot.
  pub suppressed_shot: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Shot that jams the weapon. Defaults to `shot`.
  pub misfired_shot: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Trigger pulled with nothing loaded.
  pub empty_click: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Trigger pulled while the weapon is jammed. Defaults to `empty_click`.
  pub jammed_click: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Reloading.
  pub reload: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Reloading with nothing loaded. Defaults to `reload`.
  pub reload_empty: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Clearing a jam. Defaults to `reload`.
  pub reload_jammed: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Reloading when only one round goes in, as into one of two barrels. Defaults to `reload`.
  pub reload_one: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Switching the fire mode.
  pub switch_mode: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Opening a weapon that loads one round at a time.
  pub open: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Loading one round of a weapon that loads one at a time.
  pub add_cartridge: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Closing a weapon that loads one round at a time.
  pub close: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Closing a weapon that was opened empty. Defaults to `close`.
  pub close_empty: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Switching to this attack of the weapon from its other one.
  pub switch_attack: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Readying the weapon for a throw, as by pulling the pin of a grenade.
  pub throw_start: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Strike with the weapon, whether or not it hits anybody.
  pub strike: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Sounds that differ in the player's own hands.
  pub player: WeaponPlayerSounds,
}

impl WeaponSounds {
  /// Returns the sound that `event` plays, or `None` where the weapon is silent. The player's own sounds come first
  /// where `is_player` is set.
  ///
  /// A suppressed shot plays as any other only where the weapon has no sound for it.
  ///
  /// xray16: `PlaySoundShot`, `PlayReloadSound`, `OnEmptyClick`, `switch2_Showing`, `switch2_Hiding`, `OnNextFireMode`
  /// and the stages of a reload by single cartridges.
  pub(crate) fn find_played(
    &self,
    event: WeaponEventKind,
    is_player: bool,
  ) -> Option<&DefinitionReference<SoundDefinitionKind>> {
    let suppressed = matches!(
      event,
      WeaponEventKind::Shot {
        is_suppressed: true,
        ..
      }
    )
    .then(|| {
      is_player
        .then_some(&self.player.suppressed_shot)
        .into_iter()
        .chain([&self.suppressed_shot])
    });
    let own = is_player.then(|| self.player.list_for(event));

    suppressed
      .into_iter()
      .flatten()
      .chain(own.into_iter().flatten())
      .chain(self.list_for(event))
      .find_map(Option::as_ref)
  }

  /// Returns the sounds of every event, the player's own included.
  pub(crate) fn list(&self) -> impl Iterator<Item = &DefinitionReference<SoundDefinitionKind>> {
    let Self {
      draw,
      holster,
      shot,
      suppressed_shot,
      misfired_shot,
      empty_click,
      jammed_click,
      reload,
      reload_empty,
      reload_jammed,
      reload_one,
      switch_mode,
      open,
      add_cartridge,
      close,
      close_empty,
      switch_attack,
      throw_start,
      strike,
      player,
    } = self;

    [
      draw,
      holster,
      shot,
      suppressed_shot,
      misfired_shot,
      empty_click,
      jammed_click,
      reload,
      reload_empty,
      reload_jammed,
      reload_one,
      switch_mode,
      open,
      add_cartridge,
      close,
      close_empty,
      switch_attack,
      throw_start,
      strike,
    ]
    .into_iter()
    .flatten()
    .chain(player.list())
  }

  /// Returns the sounds that `event` may play in anyone's hands. The first that is set plays.
  fn list_for(&self, event: WeaponEventKind) -> Vec<&Option<DefinitionReference<SoundDefinitionKind>>> {
    match event {
      WeaponEventKind::Show => vec![&self.draw],
      WeaponEventKind::Hide => vec![&self.holster],
      WeaponEventKind::Shot { is_misfired: true, .. } => vec![&self.misfired_shot, &self.shot],
      WeaponEventKind::Shot { .. } => vec![&self.shot],
      WeaponEventKind::EmptyClick { is_misfired: true } => vec![&self.jammed_click, &self.empty_click],
      WeaponEventKind::EmptyClick { is_misfired: false } => vec![&self.empty_click],
      WeaponEventKind::Reload {
        is_empty,
        is_misfired,
        is_single,
      } => [
        is_misfired.then_some(&self.reload_jammed),
        is_single.then_some(&self.reload_one),
        is_empty.then_some(&self.reload_empty),
        Some(&self.reload),
      ]
      .into_iter()
      .flatten()
      .collect(),
      WeaponEventKind::SwitchMode => vec![&self.switch_mode],
      WeaponEventKind::SwitchAttack => vec![&self.switch_attack],
      WeaponEventKind::Open => vec![&self.open],
      WeaponEventKind::AddCartridge => vec![&self.add_cartridge],
      WeaponEventKind::Close { is_empty: true } => vec![&self.close_empty, &self.close],
      WeaponEventKind::Close { is_empty: false } => vec![&self.close],
      WeaponEventKind::ThrowStart => vec![&self.throw_start],
      WeaponEventKind::Strike => vec![&self.strike],
    }
  }
}
