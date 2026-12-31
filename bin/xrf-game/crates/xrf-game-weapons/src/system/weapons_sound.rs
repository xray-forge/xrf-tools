use xrf_game_contract::{SoundCue, SoundKind, SoundReference};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_math::glam::Vec3;

use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_configs::WeaponConfigs;
use crate::event::weapon_event::WeaponEvent;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// Height above the holder's feet from which a weapon sounds, in metres. It is about where the weapon is held. X-Ray
  /// uses the muzzle (`get_LastFP`).
  pub const SOUND_HEIGHT: f32 = 1.5;

  /// Adds the sound of each of `events` to `cues`, from the position of the weapon's holder. The weapons of `player`
  /// use the player's own sounds.
  pub(crate) fn choose_sounds(
    configs: &WeaponConfigs,
    events: &[WeaponEvent],
    player: ObjectId,
    objects: &ObjectRegistry,
    cues: &mut Vec<SoundCue>,
  ) {
    for event in events {
      // The hands draw the weapon and put it away, whichever attack it is in.
      let config: Option<&WeaponConfig> = match event.kind {
        WeaponEventKind::Show | WeaponEventKind::Hide => configs.get(&event.config.weapon),
        _ => configs.find(&event.config),
      };
      let Some(sound) = config.and_then(|config| config.find_sound(event.kind, event.owner == player)) else {
        continue;
      };

      cues.push(SoundCue {
        kind: Self::get_sound_kind(event.kind),
        reference: SoundReference::Definition(String::from(sound.get_name())),
        object: event.owner,
        position: Self::get_holder_position(objects, event.owner) + Vec3::Y * Self::SOUND_HEIGHT,
        volume: 1.0,
      });
    }
  }

  /// Returns the sound kind of an event. Every action but a shot and a strike counts as handling the weapon.
  pub(crate) fn get_sound_kind(kind: WeaponEventKind) -> SoundKind {
    match kind {
      WeaponEventKind::Show => SoundKind::WeaponDraw,
      WeaponEventKind::Hide => SoundKind::WeaponHolster,
      WeaponEventKind::Shot { .. } => SoundKind::WeaponShot,
      WeaponEventKind::Strike => SoundKind::WeaponStrike,
      WeaponEventKind::EmptyClick { .. } => SoundKind::WeaponEmptyClick,
      WeaponEventKind::Reload { .. }
      | WeaponEventKind::SwitchMode
      | WeaponEventKind::SwitchAttack
      | WeaponEventKind::Open
      | WeaponEventKind::AddCartridge
      | WeaponEventKind::Close { .. }
      | WeaponEventKind::ThrowStart => SoundKind::WeaponReload,
    }
  }
}
