use xrf_ltx::Ltx;

use crate::import::definition_import::DefinitionImport;

const SYSTEM: &str = "\
[wpn_ak74]
class = WP_AK74
ammo_class = ammo_5.45x39_ap, ammo_lost
ammo_mag_size = 30
rpm = 570
rpm_mode_2 = 570
fire_modes = 1, 0, 3, -1
tri_state_reload = on
hit_power = 0.31, 0.31, 0.3, 0.2
hit_impulse = 100
fire_distance = 200
bullet_speed = 550
fire_dispersion_base = 0.33
crosshair_inertion = 5.91
PDM_disp_base = 0.5
PDM_disp_vel_factor = 1
cam_relax_speed = -10
cam_dispersion = 1
cam_dispersion_frac = 0.7
cam_max_angle = 50
cam_max_angle_horz = 5
cam_step_angle_horz = 0.35
cam_return = 1
zoom_cam_dispersion = 0.9
zoom_cam_max_angle = 50
misfire_start_condition = 0.6
misfire_end_prob = 0.043
condition_shot_dec = 0.001
condition_queue_shot_dec = 0.001
scope_status = 2
scopes_sect = scope_ak74, scope_lost
silencer_status = 1
grenade_launcher_status = 2
grenade_launcher_name = wpn_addon_lost
grenade_launcher_x = 114
grenade_launcher_y = 21

[scope_ak74]
scope_name = wpn_addon_scope_x2.7
scope_x = 47
scope_y = 0

[wpn_addon_scope_x2.7]
class = WP_SCOPE

[ammo_5.45x39_ap]
class = AMMO_S
k_dist = 1
k_ap = 0.65
buck_shot = 1
impair = 1.2

[wpn_rpg7]
class = WP_RPG7
ammo_class = ammo_og-7b

[wpn_broken]
class = WP_BM16
rpm = 0
";

/// The text of the file at `path` of the import.
fn text(import: &DefinitionImport, path: &str) -> String {
  import
    .files
    .iter()
    .find(|file| file.path == path)
    .map(|file| file.text.replace("\r\n", "\n"))
    .expect("the file")
}

#[test]
fn writes_what_firearms_and_rounds_say_away_from_the_games_defaults() {
  let import: DefinitionImport =
    DefinitionImport::read(&Ltx::read_from_str(SYSTEM).expect("the config")).expect("imported");
  let firearms: String = text(&import, "weapons/firearms.ltx");
  let (rifle, broken) = firearms.split_once("\n[weapon.wpn_broken]").expect("both firearms");

  assert_eq!(
    text(&import, "weapons/ammo.ltx"),
    "[ammo.ammo_5_45x39_ap]\nwear_factor = 1.2\narmor_piercing = 0.65\n"
  );
  assert_eq!(
    rifle,
    "\
[weapon.wpn_ak74]
kind = magazined
ammo = ammo_5_45x39_ap
magazine_size = 30

[weapon.wpn_ak74.fire]
rate = 570
modes = single, 3, automatic

[weapon.wpn_ak74.bullet]
speed = 550
distance = 200
hit_power = 0.31
novice_hit_power = 0.2
stalker_hit_power = 0.3
impulse = 100

[weapon.wpn_ak74.dispersion]
base = 0.33
holder.base = 0.5

[weapon.wpn_ak74.recoil]
relax_speed = 10
dispersion = 1
max_vertical = 50
max_horizontal = 5
step_horizontal = 0.35

[weapon.wpn_ak74.zoom_recoil]
dispersion = 0.9

[weapon.wpn_ak74.misfire]
start_condition = 0.6
end_probability = 0.043

[weapon.wpn_ak74.wear]
first_shot = 0.001

[weapon.wpn_ak74.addons]
scope.fits.1.item = wpn_addon_scope_x2_7
scope.fits.1.picture_x = 0.94
silencer.is_built_in = true
"
  );
  assert!(
    broken.starts_with("\nkind = double_barrel\nmagazine_size = 1\n"),
    "{broken}"
  );

  let notes: Vec<String> = import.notes.iter().map(ToString::to_string).collect();

  for note in [
    "[wpn_ak74] ammo_class: 'ammo_lost' is no ammo section, so it is left out",
    "[wpn_ak74] fire_modes: '0' is no count of shots, so it is left out",
    "[wpn_ak74] scope_name: of [scope_lost] is missing, so no addon is written of it",
    "[wpn_ak74]: takes the addon 'wpn_addon_lost', which is no item, so it is left out",
    "[wpn_rpg7]: is no firearm the game fires yet, so it is written as an item alone",
    "[wpn_broken] ammo_class: names no ammo, so the game refuses it until its `ammo` is written",
    "[wpn_broken] rpm: fires nothing, so it is written as 600",
    "[wpn_broken] bullet_speed: is missing, so it is written as 0",
  ] {
    assert!(notes.iter().any(|it| it == note), "{note}: {notes:#?}");
  }
}
