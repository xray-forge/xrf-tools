use xray_spawn::ClsId;
use xrf_game_contract::{SoundCue, SoundKind};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::RandomStreams;
use xrf_math::glam::Vec3;

use crate::config::weapon_configs::WeaponConfigs;
use crate::event::weapon_event::WeaponEvent;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// Height above the holder's feet from which a weapon sounds, in metres. It is about where the weapon is held. X-Ray
  /// uses the muzzle (`get_LastFP`).
  pub const SOUND_HEIGHT: f32 = 1.5;

  /// Picks the sounds of `events`, one of each layer, from the position of the weapon's holder. The weapon and `tick`
  /// address each draw.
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
      let is_player: bool = Self::is_actor(objects, event.owner);
      let position: Vec3 = Self::get_holder_position(objects, event.owner) + Vec3::Y * Self::SOUND_HEIGHT;

      for layer in config.sounds.find_played(event.kind, config.kind, is_player) {
        let index: usize = Self::draw_below(random.next(Self::SOUND_DOMAIN, event.weapon, tick), layer.files.len());

        if let Some(file) = layer.files.get(index) {
          cues.push(SoundCue {
            kind: Self::get_sound_kind(event.kind),
            reference: file.clone(),
            object: event.owner,
            position,
            volume: layer.volume,
          });
        }
      }
    }
  }

  /// Returns whether `holder` is the actor, whose weapons use the player's own sounds.
  fn is_actor(objects: &ObjectRegistry, holder: ObjectId) -> bool {
    objects
      .get_records()
      .get(holder)
      .is_some_and(|record| record.class == ClsId::SActor)
  }

  /// Returns the sound kind of an event. Every action but a shot counts as handling the weapon.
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
}
