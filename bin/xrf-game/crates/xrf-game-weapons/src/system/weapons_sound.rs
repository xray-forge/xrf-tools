use xrf_game_contract::{SoundCue, SoundKind};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::RandomStreams;
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::config::weapon_configs::WeaponConfigs;
use crate::config::weapon_kind::WeaponKind;
use crate::config::weapon_sound::WeaponSound;
use crate::event::weapon_event::WeaponEvent;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// Metres above the holder's feet a weapon sounds at for listeners elsewhere, about where it is held; X-Ray plays it
  /// at the muzzle (`get_LastFP`).
  pub const SOUND_HEIGHT: f32 = 1.5;

  /// Chooses the sounds of `events`, as `PlaySound` plays a line's layers: each layer one of its variants, drawn at its
  /// own address of the weapon and `tick`, from where its holder stands. The actor's lines come first for the actor's
  /// weapons, as `CWeapon` loads them when its parent is the actor.
  pub(crate) fn choose_sounds(
    configs: &WeaponConfigs,
    events: &[WeaponEvent],
    objects: &ObjectRegistry,
    random: &mut RandomStreams,
    tick: u64,
    cues: &mut Vec<SoundCue>,
  ) {
    for event in events {
      let Some(config) = configs.get(&event.section) else {
        continue;
      };
      let is_actor: bool = Self::is_actor(objects, event.owner);
      let Some(sound): Option<&WeaponSound> = Self::list_sound_keys(event.kind, config.kind, is_actor)
        .into_iter()
        .find_map(|key| config.sounds.get(key))
      else {
        continue;
      };
      let position: Vec3 = Self::get_holder_position(objects, event.owner) + Vec3::Y * Self::SOUND_HEIGHT;

      for layer in &sound.layers {
        let index: usize = Self::draw_below(random.next(Self::SOUND_DOMAIN, event.weapon, tick), layer.len());

        if let Some(variant) = layer.get(index) {
          cues.push(SoundCue {
            kind: Self::get_sound_kind(event.kind),
            reference: variant.reference.clone(),
            object: event.owner,
            position,
            volume: variant.volume,
          });
        }
      }
    }
  }

  /// Whether `holder` is the actor, whose weapons sound the actor's lines.
  fn is_actor(objects: &ObjectRegistry, holder: ObjectId) -> bool {
    objects
      .get_records()
      .get(holder)
      .is_some_and(|record| record.class == ClsId::SActor)
  }

  /// What the sounds of `kind` are to those who hear them: everything done to a weapon in hand but firing it is
  /// handling it.
  pub(crate) fn get_sound_kind(kind: WeaponEventKind) -> SoundKind {
    match kind {
      WeaponEventKind::Show => SoundKind::WeaponDraw,
      WeaponEventKind::Hide => SoundKind::WeaponHolster,
      WeaponEventKind::Shot { .. } => SoundKind::WeaponShot,
      WeaponEventKind::EmptyClick { .. } => SoundKind::WeaponEmptyClick,
      WeaponEventKind::Reload { .. }
      | WeaponEventKind::SwitchMode
      | WeaponEventKind::Open
      | WeaponEventKind::AddCartridge
      | WeaponEventKind::Close { .. } => SoundKind::WeaponReload,
    }
  }

  /// The lines `kind` plays on a weapon of class `weapon`, the first it gives winning, as `PlaySoundShot`,
  /// `PlayReloadSound`, `OnEmptyClick`, `switch2_Showing`, `switch2_Hiding`, `OnNextFireMode` and the shotgun's reload
  /// stages fall back; the actor's lines lead only for an actor's weapon (`is_actor`).
  pub(crate) fn list_sound_keys(kind: WeaponEventKind, weapon: WeaponKind, is_actor: bool) -> Vec<&'static str> {
    let keys: Vec<&'static str> = Self::list_all_sound_keys(kind, weapon);

    if is_actor {
      keys
    } else {
      keys.into_iter().filter(|key| !key.contains("_actor")).collect()
    }
  }

  /// Every line `kind` may play on a weapon of class `weapon`, the actor's included, in the order they fall back.
  fn list_all_sound_keys(kind: WeaponEventKind, weapon: WeaponKind) -> Vec<&'static str> {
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
