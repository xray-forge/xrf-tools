use xrf_game_world::RandomStreams;
use xrf_random::{RandomAddress, RandomStream};

use crate::config::ammo_config::AmmoConfig;
use crate::config::camera_recoil::CameraRecoil;
use crate::config::weapon_config::WeaponConfig;
use crate::event::view_kick::ViewKick;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_recoil::WeaponRecoil;
use crate::system::weapons::Weapons;
use crate::system::weapons_context::WeaponsContext;

impl Weapons {
  const RECOIL_DOMAIN: u64 = RandomAddress::domain("weapons.recoil");

  /// `on_weapon_shot_start`: a shot of the weapon in `hand` climbs the player's view by its aiming recoil while aimed,
  /// else its hip one; another weapon's recoil starts over, the same weapon's takes the config. A weapon of no modes
  /// fires single shots, as `GetCurrentFireMode` answers 1. The draws are the weapon's next stream of the tick.
  pub(crate) fn kick(
    &mut self,
    hand: &WeaponHand,
    (config, ammo): (&WeaponConfig, &AmmoConfig),
    random: &mut RandomStreams,
  ) {
    let camera: CameraRecoil = if hand.is_zoomed {
      config.zoom_recoil
    } else {
      config.recoil
    };
    let mode: u8 = self.get_item_or_new((hand.item, config)).fire_mode;
    let is_single_shot: bool = config.fire_modes.is_empty() || config.get_queue_size(mode) == 1;
    let mut stream: RandomStream = self.next_stream(Self::RECOIL_DOMAIN, hand.item, random);
    let recoil: &mut WeaponRecoil = match &mut self.recoil {
      Some(recoil) if recoil.weapon == hand.item => {
        recoil.config = camera;
        recoil
      }
      other => other.insert(WeaponRecoil::new(hand.item, camera)),
    };

    recoil.shot((hand.shots, ammo.camera_dispersion_factor, is_single_shot), &mut stream);
  }

  /// `CActor::update_camera`: the recoil updates over `seconds` and turns the player's view by what changed; one no
  /// longer active goes.
  pub(crate) fn update_recoil(&mut self, seconds: f32, context: &mut WeaponsContext<'_>) {
    let Some(recoil) = &mut self.recoil else {
      return;
    };
    let (vertical, horizontal): (f32, f32) = recoil.update(seconds);

    if vertical != 0.0 || horizontal != 0.0 {
      context.kicks.push(ViewKick {
        owner: context.player,
        pitch: -vertical,
        yaw: -horizontal,
      });
    }

    if !recoil.is_active {
      self.recoil = None;
    }
  }
}
