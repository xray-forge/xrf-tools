use std::collections::BTreeMap;

use xrf_weapon::{WeaponAddons, WeaponBoneVisibility};

use crate::config::camera_recoil::CameraRecoil;
use crate::config::weapon_ballistics::WeaponBallistics;
use crate::config::weapon_kind::WeaponKind;
use crate::config::weapon_light::WeaponLight;
use crate::config::weapon_misfire::WeaponMisfire;
use crate::config::weapon_sound::WeaponSound;

/// What a firearm's section says of how it fires, loads and wears, as `CWeapon::Load`, `CShootingObject::Load`,
/// `CWeaponMagazined::Load` and `CWeaponShotgun::Load` read it.
#[derive(Clone, Debug, PartialEq)]
pub struct WeaponConfig {
  pub kind: WeaponKind,
  /// The section of its first-person motions and model (`hud`).
  pub hud: String,
  /// Seconds between shots, 60 over `rpm`, and in a burst of two or more or a cycled-down start (`rpm_mode_2`, else
  /// `rpm`).
  pub shot_time: f32,
  pub mode_shot_time: f32,
  /// Whether the first shots of a burst fire at the burst rate (`cycle_down`).
  pub is_cycle_down: bool,
  /// Shots a trigger pull fires in each mode, -1 for automatic (`fire_modes`); empty for a weapon of one mode.
  pub fire_modes: Vec<i8>,
  /// Rounds a full magazine holds (`ammo_mag_size`).
  pub magazine_size: u16,
  /// Ammo sections it loads (`ammo_class`), its first the one a new weapon takes.
  pub ammo_classes: Vec<String>,
  pub misfire: WeaponMisfire,
  /// Condition the first shot of a pull wears off (`condition_shot_dec`), and each one after
  /// (`condition_queue_shot_dec`, else the first's).
  pub condition_shot_dec: f32,
  pub condition_queue_shot_dec: f32,
  /// Whether a shotgun opens, loads a cartridge at a time and closes (`tri_state_reload`), and closes an action opened
  /// empty after its first cartridge (`bas_state_reload`).
  pub is_tri_state_reload: bool,
  pub is_empty_close: bool,
  /// The addons it takes, and the bones of its model they show.
  pub addons: WeaponAddons,
  /// Whether it aims down the sights (`zoom_enabled`).
  pub is_zoom_enabled: bool,
  /// Seconds the hands take toward the sights and back, about two fifths of the way in that time
  /// (`zoom_rotate_time`).
  pub zoom_rotate_time: f32,
  /// The share of 83 degrees the first-person lens sees vertically while it is drawn (`hud_fov`, else X-Ray's
  /// default, with `hud_fov_addition_modifier`), `CHudItem::GetBaseHudFov`.
  pub hud_fov: f32,
  /// The motion mark a reload fills the magazine at (`motion_mark_reload`); `None` for the first mark the reload
  /// motion reaches, else its end.
  pub reload_mark: Option<String>,
  /// Whether its model shows the rounds left (`bullet_bones`), whose `lmg_reload` mark then only shows them.
  pub has_bullet_bones: bool,
  /// The sound lines its class loads that it gives, by key (`snd_shoot`, `snd_reload` and the rest); silencer and
  /// grenade launcher lines are not read.
  pub sounds: BTreeMap<String, WeaponSound>,
  /// The muzzle flame particles (`flame_particles`), and with a silencer (`silencer_flame_particles`).
  pub flame_particles: Option<String>,
  pub silencer_flame_particles: Option<String>,
  /// The smoke a shot leaves at the muzzle (`smoke_particles`).
  pub smoke_particles: Option<String>,
  /// The shot's flash; `None` where `light_disabled` turns it off.
  pub light: Option<WeaponLight>,
  pub ballistics: WeaponBallistics,
  /// How its shots climb the view from the hip, and while aiming.
  pub recoil: CameraRecoil,
  pub zoom_recoil: CameraRecoil,
}

impl WeaponConfig {
  /// Shots a pull fires in mode `index`, -1 for automatic: a weapon listing no modes keeps `CWeaponMagazined`'s endless
  /// queue (`WEAPON_ININITE_QUEUE`).
  pub fn get_queue_size(&self, index: u8) -> i8 {
    self.fire_modes.get(usize::from(index)).copied().unwrap_or(-1)
  }

  /// The mode a weapon is made in, the last listed (`m_iCurFireMode = ModesCount - 1`).
  pub fn get_start_fire_mode(&self) -> u8 {
    u8::try_from(self.fire_modes.len().saturating_sub(1)).unwrap_or(u8::MAX)
  }

  /// Seconds the next shot waits once `fired` shots of a pull in a mode firing `queue` shots have gone: the burst rate
  /// for bursts of two or more, and for a cycled-down weapon's opening shots short of its longest burst
  /// (`cycleDownCheck`).
  pub fn get_shot_time(&self, queue: i8, fired: u32) -> f32 {
    let longest: i8 = self.fire_modes.iter().copied().max().unwrap_or(0);
    let is_cycled_down: bool = self.is_cycle_down && longest > 1 && i64::from(fired) < i64::from(longest) - 1;

    if queue >= 2 || is_cycled_down {
      self.mode_shot_time
    } else {
      self.shot_time
    }
  }

  /// Condition shot number `shot` of a pull wears off, `CWeaponMagazined::GetWeaponDeterioration`.
  pub fn get_wear(&self, shot: u32) -> f32 {
    if shot == 1 {
      self.condition_shot_dec
    } else {
      self.condition_queue_shot_dec
    }
  }

  /// The addon bones of its first-person model shown or hidden, in the order `CWeapon::UpdateHUDAddonsVisibility` sets
  /// them.
  pub fn list_addon_bones(&self) -> Vec<WeaponBoneVisibility> {
    // todo: Weapons carry no attached addons yet, so every attachable addon counts as detached.
    self.addons.list_bones(|_| false)
  }
}
