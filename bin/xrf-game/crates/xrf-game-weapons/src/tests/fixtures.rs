use xrf_game_config::{ConfigFile, ConfigIssues};

use crate::config::weapon_configs::WeaponConfigs;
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
rpm = 600
rpm_mode_2 = 1200
fire_modes = 1, 3, -1
ammo_class = ammo_5.45x39_fmj, ammo_5.45x39_ap
ammo_mag_size = 30
misfire_start_condition = 0.7
misfire_end_condition = 0.1
misfire_start_prob = 0.01
misfire_end_prob = 0.2
condition_shot_dec = 0.001
scope_status = 2
scopes_sect = scope_ak74
silencer_status = 2
silencer_name = wpn_addon_silencer
silencer_x = 227
silencer_y = 12
grenade_launcher_status = 0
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
fire_dispersion_base = 0.5
fire_dispersion_condition_factor = 2
hit_power = 0.6, 0.5, 0.4
hit_impulse = 120
fire_distance = 600
bullet_speed = 900
crosshair_inertion = 2
ap_modifier = 1.5
hit_probability_gd_novice = 0.8
hit_probability_gd_stalker = 0.6
hit_probability_gd_master = 0.4
PDM_disp_base = 2
PDM_disp_vel_factor = 1
PDM_disp_accel_factor = 1
PDM_disp_crouch = 1
PDM_disp_crouch_no_acc = 1
cam_return = 0
cam_relax_speed = 10
cam_dispersion = 0.5
cam_dispersion_frac = 1
cam_dispersion_inc = 0.1
cam_max_angle = 2
cam_max_angle_horz = 50
cam_step_angle_horz = 1
zoom_cam_dispersion = 0.25

[scope_ak74]
scope_name = wpn_addon_scope
scope_x = 47
scope_y = 0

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
impair = 1

[ammo_5.45x39_ap]
k_dist = 1.2
k_disp = 0.8
k_hit = 1.1
k_impulse = 1
k_bullet_speed = 1.05
k_ap = 0.3
k_cam_dispersion = 2
buck_shot = 1
impair = 2

[ammo_12x70_buck]
buck_shot = 8
allow_ricochet = false
can_be_unlimited = false
impair = 1.5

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
rpm = 300
ammo_class = ammo_12x70_buck
ammo_mag_size = 2
misfire_start_condition = 0.5
misfire_end_prob = 0.1
condition_shot_dec = 0.002
condition_queue_shot_dec = 0.004
scope_status = 0
silencer_status = 0
grenade_launcher_status = 0
zoom_enabled = false
light_disabled = true
snd_reload = weapons\\bm16_reload
snd_reload_1 = weapons\\bm16_reload_one
snd_reload_empty = weapons\\bm16_reload_empty

[wpn_spas12]
class = WP_ASHTG
hud = wpn_spas12_hud
rpm = 120
ammo_class = ammo_12x70_buck
ammo_mag_size = 4
tri_state_reload = true
misfire_start_condition = 0.5
misfire_end_prob = 0.1
condition_shot_dec = 0.002
scope_status = 0
silencer_status = 0
grenade_launcher_status = 0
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
  WeaponConfigs::read(
    &ConfigFile::parse("system.ltx", SYSTEM).expect("parsed"),
    &hands(),
    &mut ConfigIssues::default(),
  )
}
