use serde::Serialize;
use xrf_game_contract::SoundDefinitionKind;
use xrf_game_definition::DefinitionReference;
use xrf_game_objects::EntityName;

use crate::config::camera_recoil::CameraRecoil;
use crate::config::weapon_ballistics::WeaponBallistics;
use crate::definition::ammo_definition::AmmoDefinition;
use crate::definition::defined_weapon::DefinedWeapon;
use crate::definition::fire_mode::FireMode;
use crate::definition::weapon_definition::WeaponDefinition;
use crate::definition::weapon_launch::WeaponLaunch;
use crate::definition::weapon_misfire::WeaponMisfire;
use crate::definition::weapon_muzzle::WeaponMuzzle;
use crate::definition::weapon_sight::WeaponSight;
use crate::definition::weapon_sounds::WeaponSounds;
use crate::definition::weapon_strike::WeaponStrike;
use crate::definition::weapon_throw::WeaponThrow;
use crate::event::weapon_event_kind::WeaponEventKind;

/// Runtime values of one attack of a weapon, made from its definition. Angles are in radians and fire rates in seconds
/// a shot. One that is thrown or strikes takes no ammo, has no fire modes and holds no rounds.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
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
  /// Throw of the weapon itself; `None` for one that stays in the hand.
  pub throw: Option<WeaponThrow>,
  /// Strike with the weapon; `None` for one that fires or is thrown.
  pub strike: Option<WeaponStrike>,
  /// View recoil from the hip, and while aiming.
  pub recoil: CameraRecoil,
  pub aim_recoil: CameraRecoil,
}

impl WeaponConfig {
  /// Mark that only shows the rounds of a model that shows them.
  const BULLETS_MARK: &'static str = "lmg_reload";

  /// Creates the runtime values of the weapon that `weapon` defines.
  pub fn of_definition(weapon: &DefinedWeapon) -> Self {
    let definition: &WeaponDefinition = &weapon.definition;
    let base: Self = Self {
      hud: definition.hud.as_ref().map(|hud| String::from(hud.get_name())),
      is_aim_enabled: definition.aim.is_enabled,
      aim_hands_time: definition.aim.hands_time,
      sight: definition.sight,
      hud_field_of_view: definition.hud_field_of_view,
      sounds: definition.sounds.clone(),
      throw: definition.throw,
      strike: definition.strike.clone(),
      ..Self::default()
    };
    let Some(gun) = &definition.gun else {
      return base;
    };
    let shot_time: f32 = 60.0 / gun.fire.rate;
    let recoil: CameraRecoil = CameraRecoil::of_definition(&gun.recoil);

    Self {
      shot_time,
      mode_shot_time: gun.fire.burst_rate.map_or(shot_time, |rate| 60.0 / rate),
      is_cycle_down: gun.fire.is_burst_rate_first,
      fire_modes: gun.fire.modes.iter().copied().map(FireMode::get_queue_size).collect(),
      magazine_size: gun.magazine_size,
      ammo_classes: weapon.ammo_classes.clone(),
      misfire: gun.misfire,
      condition_shot_dec: gun.wear.first_shot,
      condition_queue_shot_dec: gun.wear.next_shot.unwrap_or(gun.wear.first_shot),
      is_reload_by_round: gun.reload.is_by_round,
      is_empty_close: gun.reload.is_empty_close,
      is_reload_automatic: gun.reload.is_automatic,
      reload_mark: gun.reload.mark.clone(),
      has_bullet_bones: gun.reload.has_round_bones,
      muzzle: gun.muzzle.clone(),
      suppressed_muzzle: gun.suppressed_muzzle.clone(),
      is_suppressed: gun.is_suppressed,
      ballistics: WeaponBallistics::of_definition(gun.bullet.as_ref(), &gun.dispersion),
      launch: gun.launch,
      aim_recoil: recoil.with_aim(&gun.aim_recoil),
      recoil,
      ..base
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

  /// Returns whether it loads rounds and shoots them.
  pub const fn is_gun(&self) -> bool {
    self.throw.is_none() && self.strike.is_none()
  }

  /// Returns every sound it may play.
  pub(crate) fn list_sounds(&self) -> impl Iterator<Item = &DefinitionReference<SoundDefinitionKind>> {
    self.list_sound_sets().flat_map(WeaponSounds::list)
  }

  /// Returns its sounds, those that replace others first.
  fn list_sound_sets(&self) -> impl Iterator<Item = &WeaponSounds> {
    self.fitted_sounds.iter().chain([&self.sounds])
  }

  /// Returns whether a reload fills the magazine at the mark `name` of its motion: any mark, or the one that the weapon
  /// names. The mark at which a model shows its rounds never does.
  pub(crate) fn is_reload_mark(&self, name: &str) -> bool {
    self.reload_mark.as_ref().is_none_or(|mark| mark == name) && !(self.has_bullet_bones && name == Self::BULLETS_MARK)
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

  /// Returns the seconds from the first of `shots` shots to the last, in the mode of a new weapon, where the trigger is
  /// pulled again as soon as it fires. Each magazine is a pull of its own. Reloads take no time here. A
  /// gun in a game may take up to a tick longer for each shot, as it fires on ticks alone.
  pub fn get_time_of_shots(&self, shots: u32) -> f32 {
    let queue: i8 = self.get_queue_size(self.get_start_fire_mode());
    let pull: u32 = u32::try_from(queue)
      .ok()
      .or(Some(u32::from(self.magazine_size)))
      .filter(|shots| *shots > 0)
      .unwrap_or(u32::MAX);
    let waits: u32 = shots.saturating_sub(1);

    (waits / pull) as f32 * self.get_time_of_pull(queue, pull) + self.get_time_of_pull(queue, waits % pull)
  }

  /// Returns the seconds that the first `shots` shots of a pull take in a mode of `queue` shots, with the wait after
  /// the last.
  fn get_time_of_pull(&self, queue: i8, shots: u32) -> f32 {
    let longest: u32 = self
      .fire_modes
      .iter()
      .filter_map(|mode| u32::try_from(*mode).ok())
      .max()
      .unwrap_or(0);
    // From then on, every shot of the pull waits as long.
    let opening: u32 = shots.min(longest);
    let opening_time: f32 = (0..opening).map(|fired| self.get_shot_time(queue, fired)).sum();

    opening_time + (shots - opening) as f32 * self.get_shot_time(queue, longest)
  }

  /// Returns the reloads between `shots` shots from a full magazine.
  pub fn count_reloads(&self, shots: u32) -> u32 {
    shots
      .saturating_sub(1)
      .checked_div(u32::from(self.magazine_size))
      .unwrap_or(0)
  }

  /// Returns the condition that shot number `shot` of a pull with `ammo` leaves of `condition`.
  pub fn get_worn_condition(&self, condition: f32, shot: u32, ammo: &AmmoDefinition) -> f32 {
    (condition - self.get_wear(shot) * ammo.wear_factor).clamp(0.0, 1.0)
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
