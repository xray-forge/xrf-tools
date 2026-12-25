use xrf_game_config::{ConfigFile, ConfigIssues, SectionNames, Severity};
use xrf_game_definition::{DefinitionLayer, DefinitionLoader, DefinitionSource};

use crate::config::weapon_configs::WeaponConfigs;
use crate::definition::weapon_definitions::WeaponDefinitions;
use crate::hud::hands_motion::HandsMotion;
use crate::hud::hands_motions::HandsMotions;

pub(crate) const RIFLE: &str = "wpn_ak74";
pub(crate) const SHOTGUN: &str = "wpn_toz34";
/// A pump shotgun loading shell by shell, four to a tube.
pub(crate) const PUMP: &str = "wpn_spas12";
pub(crate) const RIFLE_HUD: &str = "wpn_ak74_hud";
/// The rifle's two ammo types, 30 to a box, and the shotgun's, 10 to a box.
pub(crate) const FMJ: &str = "ammo_5.45x39_fmj";
pub(crate) const AP: &str = "ammo_5.45x39_ap";
pub(crate) const BUCK: &str = "ammo_12x70_buck";

pub(crate) const SYSTEM: &str = "\
[wpn_ak74]
class = WP_AK74
hud = wpn_ak74_hud
zoom_enabled = true
zoom_rotate_time = 0.2
hud_fov_addition_modifier = 0.05
snd_draw = weapons\\generic_draw
snd_shoot = wpn_ak74_snd_shoot
snd_shoot_actor_first = weapons\\ak74_first, 0.9
snd_empty = weapons\\generic_empty
snd_reload = weapons\\ak74_reload
snd_reload_empty = weapons\\ak74_reload_empty
snd_silncer_shot = weapons\\ak74_silenced
flame_particles = weapons\\generic_weapon05
smoke_particles = weapons\\generic_shoot_00
light_color = 0.6, 0.5, 0.3
light_range = 3
light_var_color = 0.05
light_var_range = 0.5
light_time = 0.2

[wpn_addon_scope_x2.7]

[wpn_ak74_snd_shoot]
snd_1_layer = weapons\\ak74_shot, 1.0, 0
snd_1_layer1 = weapons\\ak74_shot1, 0.8
snd_2_layer = weapons\\ak74_tail, 0.5

[wpn_ak74_hud]
item_visual = dynamics\\weapons\\wpn_ak74\\wpn_ak74_hud
hands_position = 0.01, -0.01, 0.1
hands_position_16x9 = 0.02, -0.01, 0.15
hands_orientation = 2, 1, 0
item_position = -0.003, 0.011, 0.008
item_orientation = -0.5, 0.7, 0
attach_place_idx = 0
aim_hud_offset_pos = -0.07, 0.05, -0.19
aim_hud_offset_rot = 0.03, 0.02, 0
fire_bone = wpn_body
fire_point = 0, 0.042, 0.684
anm_idle = hand_idle
anm_idle_aim = hand_aim
anm_reload = hand_reload, wpn_reload, 2, 0.1
anm_shots = hand_shoot
anm_show = hand_draw
anm_hide = hand_hide

[ammo_5.45x39_fmj]

[ammo_5.45x39_ap]

[ammo_12x70_buck]

[actor]
disp_base = 0.5
disp_aim = 0.1
disp_vel_factor = 1
disp_accel_factor = 0.5
disp_crouch_factor = -0.25
disp_crouch_no_acc_factor = -0.5

[wpn_toz34]
class = WP_BM16
hud = wpn_toz34_hud
zoom_enabled = false
light_disabled = true
snd_reload = weapons\\bm16_reload
snd_reload_1 = weapons\\bm16_reload_one
snd_reload_empty = weapons\\bm16_reload_empty

[wpn_spas12]
class = WP_ASHTG
hud = wpn_spas12_hud
zoom_enabled = false
snd_open_weapon = weapons\\spas12_open
snd_add_cartridge = weapons\\spas12_add
snd_close_weapon = weapons\\spas12_close

[wpn_spas12_hud]
item_visual = dynamics\\weapons\\wpn_spas12\\wpn_spas12_hud
anm_idle = hand_idle
anm_show = hand_draw
anm_hide = hand_hide
anm_shots = hand_shoot
anm_open = hand_open
anm_add_cartridge = hand_add
anm_close = hand_close

[wpn_binoc]
class = WP_BINOC
";

pub(crate) const DEFINITIONS: &str = "\
[weapon.wpn_ak74]
kind = magazined
ammo = ammo_5_45x39_fmj, ammo_5_45x39_ap
magazine_size = 30
fire.rate = 600
fire.burst_rate = 1200
fire.modes = single, 3, automatic
bullet.speed = 900
bullet.distance = 600
bullet.hit_power = 0.6
bullet.veteran_hit_power = 0.5
bullet.stalker_hit_power = 0.4
bullet.impulse = 120
bullet.armor_piercing_factor = 1.5
bullet.hit_probability = 0.8
dispersion.base = 0.5
dispersion.worn_factor = 2
dispersion.crosshair_time = 2
dispersion.holder.base = 2
recoil.relax_speed = 10
recoil.dispersion = 0.5
recoil.dispersion_increment = 0.1
recoil.dispersion_fraction = 1
recoil.max_vertical = 2
recoil.max_horizontal = 50
recoil.step_horizontal = 1
recoil.is_returning = false
zoom_recoil.dispersion = 0.25
misfire.start_condition = 0.7
misfire.end_condition = 0.1
misfire.start_probability = 0.01
misfire.end_probability = 0.2
wear.first_shot = 0.001
addons.scope.fits.1.item = wpn_addon_scope
addons.scope.fits.1.picture_x = 0.94
addons.scope.fits.2.item = wpn_addon_scope_x2_7
addons.silencer.fits.1.item = wpn_addon_silencer
addons.silencer.fits.1.picture_x = 4.54
addons.silencer.fits.1.picture_y = 0.24

[weapon.wpn_toz34]
kind = double_barrel
ammo = ammo_12x70_buck
magazine_size = 2
fire.rate = 300
bullet.speed = 0
bullet.distance = 0
bullet.hit_power = 0
bullet.impulse = 0
dispersion.base = 0
recoil.relax_speed = 0
recoil.dispersion = 0
recoil.max_vertical = 0
recoil.max_horizontal = 0
recoil.step_horizontal = 0
misfire.start_condition = 0.5
misfire.end_probability = 0.1
wear.first_shot = 0.002
wear.next_shot = 0.004

[weapon.wpn_spas12]
kind = shotgun
ammo = ammo_12x70_buck
magazine_size = 4
fire.rate = 120
reload.is_by_round = true
bullet.speed = 0
bullet.distance = 0
bullet.hit_power = 0
bullet.impulse = 0
dispersion.base = 0
recoil.relax_speed = 0
recoil.dispersion = 0
recoil.max_vertical = 0
recoil.max_horizontal = 0
recoil.step_horizontal = 0
misfire.start_condition = 0.5
misfire.end_probability = 0.1
wear.first_shot = 0.002

[ammo.ammo_5_45x39_fmj]
wear_factor = 1

[ammo.ammo_5_45x39_ap]
distance_factor = 1.2
dispersion_factor = 0.8
camera_dispersion_factor = 2
hit_factor = 1.1
speed_factor = 1.05
wear_factor = 2
armor_piercing = 0.3

[ammo.ammo_12x70_buck]
wear_factor = 1.5
pellets = 8
is_ricochet_allowed = false
can_be_unlimited = false

[item.wpn_addon_scope]
[item.wpn_addon_scope_x2_7]
[item.wpn_addon_silencer]
";

pub(crate) fn hands() -> HandsMotions {
  HandsMotions::new([
    (String::from("hand_draw"), motion(0.5, true)),
    (String::from("hand_hide"), motion(0.4, true)),
    (String::from("hand_idle"), motion(2.0, false)),
    (String::from("hand_idle_doun"), motion(1.0, false)),
    (String::from("hand_reload"), motion(3.0, true)),
    (String::from("hand_reload2"), motion(1.5, true)),
    (String::from("hand_shoot"), motion(0.2, true)),
    (String::from("hand_open"), motion(0.5, true)),
    (String::from("hand_add"), motion(0.3, true)),
    (String::from("hand_close"), motion(0.4, true)),
  ])
}

pub(crate) fn motion(length: f32, is_stopped_at_end: bool) -> HandsMotion {
  HandsMotion {
    length,
    speed: 1.0,
    is_stopped_at_end,
    marks: vec![(String::from("reload"), 1.25)],
  }
}

pub(crate) fn configs() -> WeaponConfigs {
  let system: ConfigFile = ConfigFile::parse("system.ltx", SYSTEM).expect("parsed");
  let (definitions, issues) = read_definitions(&system, DEFINITIONS);

  assert!(issues.is_empty(), "{issues:?}");

  WeaponConfigs::read(&system, &definitions, &hands(), &mut ConfigIssues::default())
}

/// Reads `definitions` for the sections of `system`, answering the weapons and each failure as it is shown:
/// the items they name are another system's to read, which a warning tells of here.
pub(crate) fn read_definitions(system: &ConfigFile, definitions: &str) -> (WeaponDefinitions, Vec<String>) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(&[DefinitionLayer {
    files: vec![DefinitionSource {
      path: String::from("weapons.ltx"),
      bytes: definitions.as_bytes().to_vec(),
    }],
  }]);
  let weapons: WeaponDefinitions = WeaponDefinitions::read(&mut loader, &SectionNames::of_system(Some(system)));

  let failures: Vec<String> = loader
    .finish()
    .iter()
    .filter(|issue| issue.severity == Severity::Failure)
    .map(ToString::to_string)
    .collect();

  (weapons, failures)
}
