use std::collections::BTreeMap;

use xrf_game_config::ConfigReader;
use xrf_ltx::Ltx;
use xrf_math::glam::Vec3;

use crate::config::camera_recoil::CameraRecoil;
use crate::config::weapon_addon_status::WeaponAddonStatus;
use crate::config::weapon_ballistics::WeaponBallistics;
use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_kind::WeaponKind;
use crate::config::weapon_light::WeaponLight;
use crate::config::weapon_misfire::WeaponMisfire;
use crate::config::weapon_sound::WeaponSound;

impl WeaponConfig {
  /// Rounds a minute standing in for a rate that is missing or not above nothing, which X-Ray only verifies.
  const FALLBACK_RPM: f32 = 600.0;

  /// Seconds standing in for a missing `zoom_rotate_time`, which X-Ray requires: the value firearms give.
  const FALLBACK_ZOOM_ROTATE_TIME: f32 = 0.25;

  /// The first-person lens's share without a `hud_fov` of its own, `psHUD_FOV_def`.
  pub const DEFAULT_HUD_FOV: f32 = 0.45;

  /// The sound lines `CWeaponMagazined`, `CWeaponShotgun` and `CWeaponBM16` load, the actor's and the misfire's only
  /// where given.
  pub const SOUND_KEYS: [&'static str; 25] = [
    "snd_draw",
    "snd_draw_actor",
    "snd_holster",
    "snd_holster_actor",
    "snd_shoot",
    "snd_shoot_actor",
    "snd_shoot_actor_first",
    "snd_shot_misfire",
    "snd_shot_misfire_actor",
    "snd_empty",
    "snd_empty_actor",
    "snd_misfire",
    "snd_misfire_actor",
    "snd_reload",
    "snd_reload_actor",
    "snd_reload_empty",
    "snd_reload_empty_actor",
    "snd_reload_misfire",
    "snd_reload_misfire_actor",
    "snd_reload_1",
    "snd_switch_mode",
    "snd_open_weapon",
    "snd_add_cartridge",
    "snd_close_weapon",
    "snd_close_weapon_empty",
  ];

  /// Reads a firearm of `kind` from its section in `ltx` as its class's `Load` does, its sound lines taking the layer
  /// sections they name from `ltx`. Keys X-Ray reads unconditionally are issues when missing and keep a default.
  pub fn read(section: &mut ConfigReader<'_, '_>, (kind, ltx): (WeaponKind, &Ltx)) -> Self {
    let rpm: f32 = Self::read_rpm(section, "rpm", None);
    let mode_rpm: f32 = Self::read_rpm(section, "rpm_mode_2", Some(rpm));
    let fire_modes: Vec<i8> = section
      .get_text("fire_modes")
      .map(|modes| Self::read_fire_modes(section, modes))
      .unwrap_or_default();
    let condition_shot_dec: f32 = section.require_or("condition_shot_dec", 0.0);
    let is_light_enabled: bool = !section.read_or("light_disabled", false);
    let recoil: CameraRecoil = CameraRecoil::read(section);

    Self {
      kind,
      hud: section.require_or("hud", String::new()),
      shot_time: 60.0 / rpm,
      mode_shot_time: 60.0 / mode_rpm,
      is_cycle_down: section.read_or("cycle_down", false),
      fire_modes,
      magazine_size: u16::try_from(section.require_or::<i32>("ammo_mag_size", 0).max(0)).unwrap_or(u16::MAX),
      ammo_classes: section.read_names("ammo_class"),
      misfire: WeaponMisfire {
        start_condition: section.require_or("misfire_start_condition", 0.0),
        end_condition: section.read_or("misfire_end_condition", 0.0),
        start_probability: section.read_or("misfire_start_prob", 0.0),
        end_probability: section.require_or("misfire_end_prob", 0.0),
      },
      condition_shot_dec,
      condition_queue_shot_dec: section.read_or("condition_queue_shot_dec", condition_shot_dec),
      is_tri_state_reload: kind != WeaponKind::Magazined && section.read_or("tri_state_reload", false),
      is_empty_close: kind != WeaponKind::Magazined && section.read_or("bas_state_reload", false),
      scope_status: Self::read_addon_status(section, "scope_status"),
      silencer_status: Self::read_addon_status(section, "silencer_status"),
      grenade_launcher_status: Self::read_addon_status(section, "grenade_launcher_status"),
      is_modular_attachments: section.read_or("modular_attachments", false),
      is_zoom_enabled: section.require_or("zoom_enabled", false),
      zoom_rotate_time: section.require_or("zoom_rotate_time", Self::FALLBACK_ZOOM_ROTATE_TIME),
      hud_fov: Self::read_hud_fov(section),
      reload_mark: section
        .get_text("motion_mark_reload")
        .filter(|mark| !mark.is_empty())
        .map(String::from),
      has_bullet_bones: section.has("bullet_bones"),
      sounds: Self::read_sounds(section.get_name(), ltx),
      flame_particles: section.read("flame_particles"),
      silencer_flame_particles: section.read("silencer_flame_particles"),
      smoke_particles: section.read("smoke_particles"),
      light: is_light_enabled.then(|| WeaponLight {
        color: section.require_or("light_color", Vec3::ZERO),
        range: section.require_or("light_range", 0.0),
        color_spread: section.require_or("light_var_color", 0.0),
        range_spread: section.require_or("light_var_range", 0.0),
        time: section.require_or("light_time", 0.0),
      }),
      ballistics: WeaponBallistics::read(section),
      zoom_recoil: recoil.read_zoom(section),
      recoil,
    }
  }

  /// The first-person lens's share as `CHudItem::GetBaseHudFov` takes it: `hud_fov` where above nothing, else the
  /// default, then `hud_fov_addition_modifier` added.
  fn read_hud_fov(section: &mut ConfigReader<'_, '_>) -> f32 {
    let base: f32 = section.read_or("hud_fov", 0.0);
    let base: f32 = if base != 0.0 { base } else { Self::DEFAULT_HUD_FOV };

    base + section.read_or("hud_fov_addition_modifier", 0.0)
  }

  /// Reads a rate in rounds a minute; `fallback` where X-Ray reads it only if present, else required.
  fn read_rpm(section: &mut ConfigReader<'_, '_>, key: &str, fallback: Option<f32>) -> f32 {
    let rpm: Option<f32> = match fallback {
      Some(fallback) => Some(section.read_or(key, fallback)),
      None => section.require(key),
    };

    match rpm {
      Some(rpm) if rpm > 0.0 => rpm,
      Some(rpm) => {
        section.push_key(key, format!("{rpm} fires nothing: give rounds a minute above 0"));

        Self::FALLBACK_RPM
      }
      None => fallback.unwrap_or(Self::FALLBACK_RPM),
    }
  }

  /// Reads `fire_modes` as `atoi` reads each comma item, a mode that is no number an issue.
  fn read_fire_modes(section: &mut ConfigReader<'_, '_>, modes: &str) -> Vec<i8> {
    let mut parsed: Vec<i8> = Vec::new();

    for mode in modes.split(',').map(str::trim) {
      match mode.parse::<i8>() {
        Ok(mode) => parsed.push(mode),
        Err(_) => section.push_key(
          "fire_modes",
          format!("'{mode}' is no shot count: give -1 for automatic"),
        ),
      }
    }

    parsed
  }

  fn read_addon_status(section: &mut ConfigReader<'_, '_>, key: &str) -> WeaponAddonStatus {
    let number: i32 = section.require_or(key, 0);

    WeaponAddonStatus::from_number(number).unwrap_or_else(|| {
      section.push_key(key, format!("{number} is no addon status: give 0, 1 or 2"));

      WeaponAddonStatus::Disabled
    })
  }

  fn read_sounds(section: &str, ltx: &Ltx) -> BTreeMap<String, WeaponSound> {
    Self::SOUND_KEYS
      .into_iter()
      .filter_map(|key| WeaponSound::read(ltx, (section, key)).map(|sound| (String::from(key), sound)))
      .collect()
  }
}
