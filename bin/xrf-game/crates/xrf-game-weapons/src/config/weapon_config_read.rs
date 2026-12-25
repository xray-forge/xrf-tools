use xrf_collections::BTreeMap;
use xrf_game_config::ConfigReader;
use xrf_ltx::Ltx;
use xrf_math::glam::Vec3;
use xrf_weapon::WeaponAddons;

use crate::config::camera_recoil::CameraRecoil;
use crate::config::weapon_ballistics::WeaponBallistics;
use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_light::WeaponLight;
use crate::config::weapon_sound::WeaponSound;
use crate::definition::fire_mode::FireMode;
use crate::definition::weapon_definition::WeaponDefinition;

impl WeaponConfig {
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

  /// Reads the firearm `definition` defines, taking the ammo of the sections `ammo_classes`. What its definition does
  /// not say yet comes of its section in `ltx` as its class's `Load` reads it, its sound lines taking the layer
  /// sections they name from `ltx`. Keys X-Ray reads unconditionally are issues when missing and keep a default.
  pub fn read(
    section: &mut ConfigReader<'_, '_>,
    definition: &WeaponDefinition,
    ammo_classes: &[String],
    ltx: &Ltx,
  ) -> Self {
    let shot_time: f32 = 60.0 / definition.fire.rate;
    let recoil: CameraRecoil = CameraRecoil::of_definition(&definition.recoil);
    let is_light_enabled: bool = !section.read_or("light_disabled", false);

    Self {
      kind: definition.kind,
      hud: section.require_or("hud", String::new()),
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
      ammo_classes: ammo_classes.to_vec(),
      misfire: definition.misfire,
      condition_shot_dec: definition.wear.first_shot,
      condition_queue_shot_dec: definition.wear.next_shot.unwrap_or(definition.wear.first_shot),
      is_tri_state_reload: definition.reload.is_by_round,
      is_empty_close: definition.reload.is_empty_close,
      addons: WeaponAddons::read(ltx, section.get_name(), &mut |key, problem| {
        section.push_key(key, problem);
      }),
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
      ballistics: WeaponBallistics::of_definition(&definition.bullet, &definition.dispersion),
      zoom_recoil: recoil.with_zoom(&definition.zoom_recoil),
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

  fn read_sounds(section: &str, ltx: &Ltx) -> BTreeMap<String, WeaponSound> {
    Self::SOUND_KEYS
      .into_iter()
      .filter_map(|key| WeaponSound::read(ltx, section, key).map(|sound| (String::from(key), sound)))
      .collect()
  }
}
