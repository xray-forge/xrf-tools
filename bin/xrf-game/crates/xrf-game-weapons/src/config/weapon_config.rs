use serde::Serialize;
use xrf_weapon::{WeaponAddons, WeaponBoneVisibility};

use crate::config::camera_recoil::CameraRecoil;
use crate::config::weapon_ballistics::WeaponBallistics;
use crate::definition::defined_weapon::DefinedWeapon;
use crate::definition::fire_mode::FireMode;
use crate::definition::weapon_definition::WeaponDefinition;
use crate::definition::weapon_kind::WeaponKind;
use crate::definition::weapon_misfire::WeaponMisfire;
use crate::definition::weapon_muzzle::WeaponMuzzle;
use crate::definition::weapon_sounds::WeaponSounds;

/// Everything of a firearm the game runs it by, made of its definition: angles in radians, rates in seconds a shot.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WeaponConfig {
  pub kind: WeaponKind,
  /// The name of the hud it is drawn by.
  pub hud: String,
  /// Seconds between shots, and in a burst of two or more or a cycled-down start.
  pub shot_time: f32,
  pub mode_shot_time: f32,
  /// Whether the first shots of a burst fire at the burst rate.
  pub is_cycle_down: bool,
  /// Shots a trigger pull fires in each mode, -1 for automatic; empty for a weapon of one mode.
  pub fire_modes: Vec<i8>,
  /// Rounds a full magazine holds.
  pub magazine_size: u16,
  /// Ammo sections it loads, its first the one a new weapon takes.
  pub ammo_classes: Vec<String>,
  pub misfire: WeaponMisfire,
  /// Condition the first shot of a pull wears off, and each one after.
  pub condition_shot_dec: f32,
  pub condition_queue_shot_dec: f32,
  /// Whether a shotgun opens, loads a cartridge at a time and closes, and closes an action opened empty after its
  /// first cartridge.
  pub is_tri_state_reload: bool,
  pub is_empty_close: bool,
  /// The addons it takes, and the bones of its model they show.
  pub addons: WeaponAddons,
  /// Whether it aims down the sights.
  pub is_zoom_enabled: bool,
  /// Seconds the hands take toward the sights and back, about two fifths of the way in that time.
  pub aim_hands_time: f32,
  /// Degrees the first-person lens sees vertically while it is drawn.
  pub hud_field_of_view: f32,
  /// The motion mark a reload fills the magazine at; `None` for the first mark the reload motion reaches, else its end.
  pub reload_mark: Option<String>,
  /// Whether its model shows the rounds left, whose `lmg_reload` mark then only shows them.
  pub has_bullet_bones: bool,
  pub sounds: WeaponSounds,
  pub muzzle: WeaponMuzzle,
  pub ballistics: WeaponBallistics,
  /// How its shots climb the view from the hip, and while aiming.
  pub recoil: CameraRecoil,
  pub zoom_recoil: CameraRecoil,
}

impl WeaponConfig {
  /// Makes the firearm `weapon` defines.
  pub fn of_definition(weapon: &DefinedWeapon) -> Self {
    let definition: &WeaponDefinition = &weapon.definition;
    let shot_time: f32 = 60.0 / definition.fire.rate;
    let recoil: CameraRecoil = CameraRecoil::of_definition(&definition.recoil);

    Self {
      kind: definition.kind,
      hud: String::from(definition.hud.get_name()),
      shot_time,
      mode_shot_time: definition.fire.burst_rate.map_or(shot_time, |rate| 60.0 / rate),
      is_cycle_down: definition.fire.is_burst_rate_first,
      fire_modes: definition
        .fire
        .modes
        .iter()
        .copied()
        .map(FireMode::get_queue_size)
        .collect(),
      magazine_size: definition.magazine_size,
      ammo_classes: weapon.ammo_classes.clone(),
      misfire: definition.misfire,
      condition_shot_dec: definition.wear.first_shot,
      condition_queue_shot_dec: definition.wear.next_shot.unwrap_or(definition.wear.first_shot),
      is_tri_state_reload: definition.reload.is_by_round,
      is_empty_close: definition.reload.is_empty_close,
      addons: weapon.addons.clone(),
      is_zoom_enabled: definition.aim.is_enabled,
      aim_hands_time: definition.aim.hands_time,
      hud_field_of_view: definition.hud_field_of_view,
      reload_mark: definition.reload.mark.clone(),
      has_bullet_bones: definition.reload.has_round_bones,
      sounds: definition.sounds.clone(),
      muzzle: definition.muzzle.clone(),
      ballistics: WeaponBallistics::of_definition(&definition.bullet, &definition.dispersion),
      zoom_recoil: recoil.with_zoom(&definition.zoom_recoil),
      recoil,
    }
  }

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
