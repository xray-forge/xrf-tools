use serde::Serialize;
use xrf_game_contract::SoundDefinitionKind;
use xrf_game_definition::DefinitionReference;
use xrf_game_objects::EntityName;

use crate::config::camera_recoil::CameraRecoil;
use crate::config::weapon_ballistics::WeaponBallistics;
use crate::definition::defined_weapon::DefinedWeapon;
use crate::definition::fire_mode::FireMode;
use crate::definition::weapon_definition::WeaponDefinition;
use crate::definition::weapon_fire::WeaponFire;
use crate::definition::weapon_launch::WeaponLaunch;
use crate::definition::weapon_misfire::WeaponMisfire;
use crate::definition::weapon_muzzle::WeaponMuzzle;
use crate::definition::weapon_sight::WeaponSight;
use crate::definition::weapon_sounds::WeaponSounds;
use crate::definition::weapon_throw::WeaponThrow;
use crate::definition::weapon_wear::WeaponWear;
use crate::event::weapon_event_kind::WeaponEventKind;

/// Runtime values of one attack of a weapon, made from its definition. Angles are in radians and fire rates in seconds
/// a shot. One that is thrown takes no ammo, has no fire modes and holds no rounds.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WeaponConfig {
  /// Name of the hud that draws the weapon; `None` for a second attack until it is a weapon's.
  pub hud: Option<String>,
  /// Seconds between shots, normally and at the burst rate.
  pub shot_time: f32,
  pub mode_shot_time: f32,
  /// Whether the first shots of a burst fire at the burst rate.
  pub is_cycle_down: bool,
  /// Shots a trigger pull fires in each mode, -1 for automatic; at least one where it fires.
  pub fire_modes: Vec<i8>,
  /// Rounds in a full magazine.
  pub magazine_size: u16,
  /// Entities of the ammo the weapon loads. A new weapon takes the first.
  pub ammo_classes: Vec<EntityName>,
  pub misfire: WeaponMisfire,
  /// Condition lost by the first shot of a pull, and by each later one.
  pub condition_shot_dec: f32,
  pub condition_queue_shot_dec: f32,
  /// Whether the weapon opens, loads one cartridge at a time and closes, and whether one opened empty closes after its
  /// first cartridge.
  pub is_reload_by_round: bool,
  pub is_empty_close: bool,
  /// Whether the weapon reloads by itself once it is empty.
  pub is_reload_automatic: bool,
  /// Whether the weapon aims down the sights.
  pub is_aim_enabled: bool,
  /// Seconds the hands take to cover about 0.9 of the way to the sights or back.
  pub aim_hands_time: f32,
  /// Sight of the weapon itself, for when none is fitted.
  pub sight: Option<WeaponSight>,
  /// Vertical field of view of the first-person lens while the weapon is drawn, in degrees.
  pub hud_field_of_view: f32,
  /// Motion mark at which a reload fills the magazine. `None` takes the first mark the reload motion reaches, else its
  /// end.
  pub reload_mark: Option<String>,
  /// Whether the model shows the rounds left. Its `lmg_reload` mark then shows them and loads nothing.
  pub has_bullet_bones: bool,
  pub sounds: WeaponSounds,
  /// Sounds of the weapon that an attachment's second attack is on, each instead of its own.
  pub fitted_sounds: Option<WeaponSounds>,
  /// Effects at the muzzle of a shot, and of a suppressed one.
  pub muzzle: WeaponMuzzle,
  pub suppressed_muzzle: WeaponMuzzle,
  /// Whether every shot is suppressed, whatever is fitted.
  pub is_suppressed: bool,
  pub ballistics: WeaponBallistics,
  /// Launch of the projectiles that rounds name; `None` for a weapon that fires bullets alone.
  pub launch: Option<WeaponLaunch>,
  /// Throw of the weapon itself; `None` for one that fires.
  pub throw: Option<WeaponThrow>,
  /// View recoil from the hip, and while aiming.
  pub recoil: CameraRecoil,
  pub aim_recoil: CameraRecoil,
}

impl WeaponConfig {
  /// Creates the runtime values of the weapon that `weapon` defines.
  pub fn of_definition(weapon: &DefinedWeapon) -> Self {
    let definition: &WeaponDefinition = &weapon.definition;
    let fire: Option<&WeaponFire> = definition.fire.as_ref();
    let wear: Option<&WeaponWear> = definition.wear.as_ref();
    let shot_time: f32 = fire.map_or(0.0, |fire| 60.0 / fire.rate);
    let shot_wear: f32 = wear.map_or(0.0, |wear| wear.first_shot);
    let recoil: CameraRecoil = definition
      .recoil
      .as_ref()
      .map(CameraRecoil::of_definition)
      .unwrap_or_default();

    Self {
      hud: definition.hud.as_ref().map(|hud| String::from(hud.get_name())),
      shot_time,
      mode_shot_time: fire
        .and_then(|fire| fire.burst_rate)
        .map_or(shot_time, |rate| 60.0 / rate),
      is_cycle_down: fire.is_some_and(|fire| fire.is_burst_rate_first),
      fire_modes: fire
        .into_iter()
        .flat_map(|fire| &fire.modes)
        .copied()
        .map(FireMode::get_queue_size)
        .collect(),
      magazine_size: definition.magazine_size.unwrap_or(0),
      ammo_classes: weapon.ammo_classes.clone(),
      misfire: definition.misfire.unwrap_or_default(),
      condition_shot_dec: shot_wear,
      condition_queue_shot_dec: wear.and_then(|wear| wear.next_shot).unwrap_or(shot_wear),
      is_reload_by_round: definition.reload.is_by_round,
      is_empty_close: definition.reload.is_empty_close,
      is_reload_automatic: definition.reload.is_automatic,
      is_aim_enabled: definition.aim.is_enabled,
      aim_hands_time: definition.aim.hands_time,
      sight: definition.sight,
      hud_field_of_view: definition.hud_field_of_view,
      reload_mark: definition.reload.mark.clone(),
      has_bullet_bones: definition.reload.has_round_bones,
      sounds: definition.sounds.clone(),
      fitted_sounds: None,
      muzzle: definition.muzzle.clone(),
      suppressed_muzzle: definition.suppressed_muzzle.clone(),
      is_suppressed: definition.is_suppressed,
      ballistics: WeaponBallistics::of_definition(definition.bullet.as_ref(), definition.dispersion.as_ref()),
      launch: definition.launch,
      throw: definition.throw,
      aim_recoil: recoil.with_aim(&definition.aim_recoil),
      recoil,
    }
  }

  /// Returns this second attack as `weapon` has it: held and aimed as the weapon is, and by a sight of the weapon's
  /// where it has none. It looks as `hud` says, else as its own does, else as the weapon.
  #[must_use]
  pub fn held_as(self, weapon: &Self, hud: Option<String>) -> Self {
    Self {
      hud: hud.or(self.hud).or_else(|| weapon.hud.clone()),
      is_aim_enabled: weapon.is_aim_enabled,
      aim_hands_time: weapon.aim_hands_time,
      hud_field_of_view: weapon.hud_field_of_view,
      sight: self.sight.or(weapon.sight),
      ..self
    }
  }

  /// Returns the sound that `event` plays, or `None` where it is silent. The player's own sounds come first where
  /// `is_player` is set.
  pub(crate) fn find_sound(
    &self,
    event: WeaponEventKind,
    is_player: bool,
  ) -> Option<&DefinitionReference<SoundDefinitionKind>> {
    self
      .list_sound_sets()
      .find_map(|sounds| sounds.find_played(event, is_player))
  }

  /// Returns every sound it may play.
  pub(crate) fn list_sounds(&self) -> impl Iterator<Item = &DefinitionReference<SoundDefinitionKind>> {
    self.list_sound_sets().flat_map(WeaponSounds::list)
  }

  /// Returns its sounds, those that replace others first.
  fn list_sound_sets(&self) -> impl Iterator<Item = &WeaponSounds> {
    self.fitted_sounds.iter().chain([&self.sounds])
  }

  /// Returns the view recoil from the hip, or while aiming.
  pub const fn get_recoil(&self, is_aiming: bool) -> &CameraRecoil {
    if is_aiming { &self.aim_recoil } else { &self.recoil }
  }

  /// Returns the effects at the muzzle of a shot.
  pub const fn get_muzzle(&self, is_suppressed: bool) -> &WeaponMuzzle {
    if is_suppressed {
      &self.suppressed_muzzle
    } else {
      &self.muzzle
    }
  }

  /// Returns the ammo that a weapon whose row says `ammo_type` is loaded with; `None` for one that takes none.
  ///
  /// A row may hold a type the weapon does not take, which X-Ray's spawn does not check. It is then the first.
  pub fn get_loaded_ammo(&self, ammo_type: u8) -> Option<&EntityName> {
    self
      .ammo_classes
      .get(usize::from(ammo_type))
      .or_else(|| self.ammo_classes.first())
  }

  /// Returns the shots a pull fires in mode `index`, -1 for automatic. An index past the modes, as one saved before the
  /// weapon lost a mode, is the last.
  pub fn get_queue_size(&self, index: u8) -> i8 {
    self
      .fire_modes
      .get(usize::from(index))
      .or_else(|| self.fire_modes.last())
      .copied()
      .unwrap_or(1)
  }

  /// Returns the mode of a new weapon, the last one listed (`m_iCurFireMode = ModesCount - 1`).
  pub fn get_start_fire_mode(&self) -> u8 {
    u8::try_from(self.fire_modes.len().saturating_sub(1)).unwrap_or(u8::MAX)
  }

  /// Returns the seconds before the next shot, after `fired` shots of a pull in a mode of `queue` shots.
  ///
  /// The burst rate applies to bursts of two or more, and to the opening shots of a cycle-down weapon until one short
  /// of its longest burst (`cycleDownCheck`).
  pub fn get_shot_time(&self, queue: i8, fired: u32) -> f32 {
    let longest: i8 = self.fire_modes.iter().copied().max().unwrap_or(0);
    let is_cycled_down: bool = self.is_cycle_down && longest > 1 && i64::from(fired) < i64::from(longest) - 1;

    if queue >= 2 || is_cycled_down {
      self.mode_shot_time
    } else {
      self.shot_time
    }
  }

  /// Returns the condition lost by shot number `shot` of a pull, as X-Ray's `CWeaponMagazined::GetWeaponDeterioration`.
  pub fn get_wear(&self, shot: u32) -> f32 {
    if shot == 1 {
      self.condition_shot_dec
    } else {
      self.condition_queue_shot_dec
    }
  }
}
