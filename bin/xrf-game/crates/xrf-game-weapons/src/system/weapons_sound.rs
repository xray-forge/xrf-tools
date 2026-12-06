use std::sync::Arc;

use xrf_game_sound::{SoundCue, SoundCueKind};
use xrf_math::glam::Vec3;

use crate::config::weapon_configs::WeaponConfigs;
use crate::config::weapon_kind::WeaponKind;
use crate::config::weapon_sound::WeaponSound;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::system::weapons::Weapons;
use crate::system::weapons_context::WeaponsContext;

impl Weapons {
  /// Metres above the holder's feet a weapon sounds at for listeners elsewhere, about where it is held; X-Ray plays it
  /// at the muzzle (`get_LastFP`).
  pub const SOUND_HEIGHT: f32 = 1.5;

  /// Chooses the sounds of the events from `first` on, as `PlaySound` plays a line's layers: each layer one of its
  /// variants, drawn at its own address. Every holder is the player, so the actor's lines come first.
  pub(crate) fn choose_sounds(&mut self, first: usize, context: &mut WeaponsContext<'_>) {
    let configs: Arc<WeaponConfigs> = self.share_configs();
    let position: Vec3 = context
      .objects
      .get_place(context.player)
      .map_or(Vec3::ZERO, |place| place.position)
      + Vec3::Y * Self::SOUND_HEIGHT;

    for event in &context.events[first..] {
      let Some(config) = configs.get(&event.section) else {
        continue;
      };
      let Some(sound): Option<&WeaponSound> = Self::list_sound_keys(event.kind, config.kind)
        .into_iter()
        .find_map(|key| config.sounds.get(key))
      else {
        continue;
      };

      for layer in &sound.layers {
        let index: usize = Self::draw_below(
          self.next_stream(Self::SOUND_DOMAIN, event.weapon, context.random),
          layer.len(),
        );

        if let Some(variant) = layer.get(index) {
          context.cues.push(SoundCue {
            kind: SoundCueKind::Weapon,
            reference: variant.reference.clone(),
            object: event.owner,
            position,
            volume: variant.volume,
          });
        }
      }
    }
  }

  /// The lines `kind` plays on a weapon of class `weapon`, the first it gives winning, as `PlaySoundShot`,
  /// `PlayReloadSound`, `OnEmptyClick`, `switch2_Showing`, `switch2_Hiding`, `OnNextFireMode` and the shotgun's reload
  /// stages fall back for an actor's weapon.
  pub(crate) fn list_sound_keys(kind: WeaponEventKind, weapon: WeaponKind) -> Vec<&'static str> {
    match kind {
      WeaponEventKind::Show => vec!["snd_draw_actor", "snd_draw"],
      WeaponEventKind::Hide => vec!["snd_holster_actor", "snd_holster"],
      WeaponEventKind::Shot { is_first, is_misfired } => {
        let mut keys: Vec<&'static str> = Vec::new();

        if is_misfired {
          keys.push("snd_shot_misfire_actor");
        }

        if is_first {
          keys.push("snd_shoot_actor_first");
        }

        keys.push("snd_shoot_actor");

        if is_misfired {
          keys.push("snd_shot_misfire");
        }

        keys.push("snd_shoot");
        keys
      }
      WeaponEventKind::EmptyClick { is_misfired: true } => vec!["snd_misfire_actor", "snd_misfire", "snd_empty"],
      WeaponEventKind::EmptyClick { is_misfired: false } => vec!["snd_empty_actor", "snd_empty"],
      // `CWeaponBM16::PlayReloadSound` has no actor, empty or misfire lines.
      WeaponEventKind::Reload { is_single: true, .. } if weapon == WeaponKind::DoubleBarrel => vec!["snd_reload_1"],
      WeaponEventKind::Reload { .. } if weapon == WeaponKind::DoubleBarrel => vec!["snd_reload"],
      WeaponEventKind::Reload { is_misfired: true, .. } => vec![
        "snd_reload_misfire_actor",
        "snd_reload_actor",
        "snd_reload_misfire",
        "snd_reload",
      ],
      WeaponEventKind::Reload { is_empty: true, .. } => vec![
        "snd_reload_empty_actor",
        "snd_reload_actor",
        "snd_reload_empty",
        "snd_reload",
      ],
      WeaponEventKind::Reload { .. } => vec!["snd_reload_actor", "snd_reload"],
      WeaponEventKind::SwitchMode => vec!["snd_switch_mode"],
      WeaponEventKind::Open => vec!["snd_open_weapon"],
      WeaponEventKind::AddCartridge => vec!["snd_add_cartridge"],
      WeaponEventKind::Close { is_empty: true } => vec!["snd_close_weapon_empty", "snd_close_weapon"],
      WeaponEventKind::Close { is_empty: false } => vec!["snd_close_weapon"],
    }
  }
}
