//! Launchers, the rounds they take and the projectiles those launch.

use std::sync::Arc;

use xrf_game_config::ConfigFile;
use xrf_ltx::{Ltx, LtxResolution};

use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;

const SYSTEM: &str = "\
[wpn_rg-6]
class = WP_RG6
ammo_class = ammo_vog-25
ammo_mag_size = 6
rpm = 100
tri_state_reload = on
launch_speed = 32
bullet_speed = 32
hit_power = 0.75
fire_modes = 1

[wpn_rpg7]
class = WP_RPG7
visual = weapons\\rpg7
ammo_class = ammo_og-7b
ammo_mag_size = 1
rpm = 200
launch_speed = 5
rocket_class = wpn_rpg7_missile
zoom_enabled = true
scope_status = 1
scope_zoom_factor = 30
max_zoom_factor = 5

[ammo_vog-25]
class = AMMO_S
box_size = 1
fake_grenade_name = wpn_fake_missile
k_hit = 2
k_cam_dispersion = 1.5

[ammo_og-7b]
class = AMMO_S
box_size = 1

[ammo_dud]
class = AMMO_S
box_size = 1
fake_grenade_name = ammo_og-7b

[wpn_fake_missile]
class = G_FAKE
visual = weapons\\vog
engine_present = false
force_explode_time = 10000
lights_enabled = true
trail_light_color = 1,0.5,0
trail_light_range = 4
fly_particles = weapons\\vog_trail
blast = 3
blast_r = 4
blast_impulse = 100
up_throw_factor = 0.7
hit_type_blast = explosion

[wpn_rpg7_missile]
class = G_RPG7
visual = weapons\\rocket
engine_present = true
engine_work_time = 3000
engine_impulse = 280
engine_impulse_up = 133,906
force_explode_time = 30000
engine_particles = weapons\\rpg_trail_00
snd_fly_sound = weapons\\rocket_fly
lights_enabled = true
trail_light_color = 0.6,0.5,0.3
trail_light_range = 15

[spare_missile]
class = G_RPG7
engine_present = true
lights_enabled = true
";

fn text(import: &XrayDefinitionImport, path: &str) -> String {
  import
    .files
    .iter()
    .find(|file| file.path == path)
    .map(|file| file.text.replace("\r\n", "\n"))
    .expect("the file")
}

fn import() -> XrayDefinitionImport {
  XrayDefinitionImport::read(
    &ConfigFile::parse("system.ltx", SYSTEM).expect("the config"),
    &XrayConfigFiles::default(),
    None,
  )
  .expect("imported")
}

#[test]
fn a_rounds_projectile_comes_from_the_round_or_from_the_launcher_that_takes_it() {
  let import: XrayDefinitionImport = import();

  assert_eq!(
    text(&import, "weapons/ammo.ltx"),
    "\
[ammo.ammo_vog-25]
projectile = wpn_fake_missile
camera_dispersion_factor = 1.5

[ammo.ammo_og-7b]
projectile = wpn_rpg7_missile

[ammo.ammo_dud]
damage_type = bullet
"
  );
  assert_eq!(
    text(&import, "weapons/projectiles.ltx"),
    "\
[projectile.wpn_fake_missile]
visual = weapons\\vog
radius = 0.05
is_facing_flight = true

[projectile.wpn_fake_missile.trail]
particles = weapons\\vog_trail
particles_offset = 1

[projectile.wpn_fake_missile.trail.light]
color = 1, 0.5, 0
range = 4

[projectile.wpn_fake_missile.fuse]
time = 10
on_contact = true

[projectile.wpn_rpg7_missile]
visual = weapons\\rocket
radius = 0.05
is_facing_flight = true

[projectile.wpn_rpg7_missile.trail]
sound = weapons.rocket_fly

[projectile.wpn_rpg7_missile.fuse]
time = 30
on_contact = true

[projectile.wpn_rpg7_missile.engine]
time = 3
acceleration = 40
lift = 19

[projectile.wpn_rpg7_missile.engine.trail]
particles = weapons\\rpg_trail_00
particles_offset = 1

[projectile.wpn_rpg7_missile.engine.trail.light]
color = 0.6, 0.5, 0.3
range = 15

[projectile.spare_missile]
radius = 0.05
is_facing_flight = true

[projectile.spare_missile.fuse]
on_contact = true
"
  );
  assert_eq!(
    text(&import, "entities/projectiles.ltx"),
    "\
[entity.wpn_fake_missile]
explosion = wpn_fake_missile
projectile = wpn_fake_missile

[entity.wpn_rpg7_missile]
projectile = wpn_rpg7_missile

[entity.spare_missile]
projectile = spare_missile
"
  );

  let notes: Vec<String> = import.notes.iter().map(ToString::to_string).collect();

  for note in [
    "[ammo_dud] fake_grenade_name: 'ammo_og-7b' is no projectile, so nothing is launched",
    "[spare_missile] engine_present: is on without a time and an impulse above 0, so it has no engine",
    "[spare_missile] lights_enabled: is on without a whole colour and a range above 0, so it gives no light",
  ] {
    assert!(notes.iter().any(|it| it == note), "{note}: {notes:?}");
  }
}

#[test]
fn a_launcher_has_a_launch_in_place_of_bullets_and_a_rocket_launcher_a_rocket_in_its_tube() {
  let import: XrayDefinitionImport = import();
  let firearms: String = text(&import, "weapons/firearms.ltx");
  let (grenades, rockets) = firearms.split_at(firearms.find("[weapon.wpn_rpg7").expect("both launchers"));

  assert!(!firearms.contains(".bullet]"), "{firearms}");

  for (launcher, lines) in [
    (
      grenades,
      &[
        "modes = single",
        "is_by_round = true",
        "[weapon.wpn_rg-6.gun.launch]\nspeed = 32\nis_drop_compensated = true",
      ][..],
    ),
    (
      rockets,
      &[
        "modes = single",
        "[weapon.wpn_rpg7.gun.launch]\nspeed = 5\n",
        "magnification = 20.4",
      ],
    ),
  ] {
    for line in lines {
      assert!(launcher.contains(line), "{line}: {launcher}");
    }
  }

  assert_eq!(
    text(&import, "items/weapons.ltx")
      .matches("loaded_nodes = grenade")
      .count(),
    1
  );
  assert!(
    !import.notes.iter().any(|note| {
      let note: String = note.to_string();

      note.contains("bullet_speed") || note.contains("k_hit") || note.contains("item alone")
    }),
    "{:?}",
    import.notes
  );
}

/// A gun that takes a launcher, another with other sounds that takes it too, and one with a launcher built in.
const UNDERBARREL: &str = "\
[wpn_ak74]
class = WP_AK74
hud = wpn_ak74_hud
ammo_class = ammo_5.45x39_fmj
ammo_mag_size = 30
fire_modes = 1, -1
rpm = 600
hit_power = 0.5
grenade_class = ammo_vog-25
grenade_flame_particles = weapons\\grenade_flame
grenade_launcher_status = 2
grenade_launcher_name = wpn_addon_grenade_launcher
grenade_launcher_x = 1
grenade_launcher_y = 2
snd_shoot_grenade = weapons\\gp30_shoot
snd_reload_grenade = weapons\\ak74_grenade
snd_switch = weapons\\ak74_switch

[wpn_abakan]:wpn_ak74
snd_reload_grenade = weapons\\abakan_grenade

[wpn_groza]:wpn_ak74
hud = wpn_groza_hud
grenade_vel = 76
grenade_launcher_status = 1

[wpn_ak74_hud]
item_visual = weapons\\ak74_hud
fire_bone = body
fire_point = 0, 1, 0
fire_bone2 = barrel
fire_point2 = 0, 0, 1
aim_hud_offset_pos = 1, 0, 0
aim_hud_offset_rot = 0, 0, 0
gl_hud_offset_pos = 2, 0, 0
gl_hud_offset_rot = 0, 0, 0
anm_idle = idle
anm_idle_w_gl = idle_fitted
anm_idle_g = idle_launcher
anm_idle_g_aim = aim_launcher
anm_shots_g = shot_launcher
anm_reload_empty_w_gl = reload_empty_fitted
anm_switch = switch_off
anm_switch_g = switch_on

[wpn_groza_hud]:wpn_ak74_hud

[wpn_addon_grenade_launcher]
class = WP_GLAUN
grenade_vel = 77

[ammo_5.45x39_fmj]
class = AMMO_S
box_size = 30

[ammo_vog-25]
class = AMMO_S
box_size = 1
fake_grenade_name = wpn_fake_missile

[wpn_fake_missile]
class = G_FAKE
";

#[test]
fn a_launcher_under_the_barrel_is_a_weapon_that_a_gun_has_built_in_or_an_attachment_brings() {
  let import: XrayDefinitionImport = XrayDefinitionImport::read(
    &ConfigFile::of_resolution(
      "system.ltx",
      Arc::new(LtxResolution::new_plain(
        Ltx::read_from_str(UNDERBARREL)
          .and_then(Ltx::into_inherited)
          .expect("the config"),
      )),
    ),
    &XrayConfigFiles::default(),
    None,
  )
  .expect("imported");
  let list_left_out = |config: &str| -> Vec<String> {
    let resolution: LtxResolution = LtxResolution::new_plain(
      Ltx::read_from_str(config)
        .and_then(Ltx::into_inherited)
        .expect("the config"),
    );

    XrayDefinitionImport::read(
      &ConfigFile::of_resolution("system.ltx", Arc::new(resolution)),
      &XrayConfigFiles::default(),
      None,
    )
    .expect("imported")
    .notes
    .iter()
    .filter(|note| note.message.contains("first gun that takes it"))
    .map(|note| note.section.clone())
    .collect()
  };

  assert_eq!(list_left_out(UNDERBARREL), [""; 0], "guns that fire it alike");
  assert_eq!(
    list_left_out(&UNDERBARREL.replace("[wpn_abakan]:wpn_ak74\n", "[wpn_abakan]:wpn_ak74\nrpm = 500\n")),
    ["wpn_abakan"]
  );

  let firearms: String = text(&import, "weapons/firearms.ltx");
  let huds: String = text(&import, "weapons/huds.ltx");
  let read = |text: &str, start: &str| -> String {
    text
      .split("\n[weapon")
      .filter(|part| part.contains(&format!(".{start}]")) || part.contains(&format!(".{start}.")))
      .collect::<Vec<&str>>()
      .join("\n")
  };
  let contain = |text: &str, lines: &[&str]| {
    for line in lines {
      assert!(text.contains(line), "{line}: {text}");
    }
  };

  contain(
    &read(&firearms, "wpn_ak74"),
    &[
      "hud = wpn_ak74_hud\n",
      "hud = wpn_ak74_hud_with_launcher",
      "secondary_hud = wpn_ak74_hud_launcher",
      "switch_attack = weapons.ak74_switch",
    ],
  );
  assert!(
    !read(&firearms, "wpn_ak74").contains("ak74_grenade"),
    "the launcher's own"
  );
  contain(
    &read(&firearms, "wpn_abakan"),
    &["sounds.reload = weapons.abakan_grenade"],
  );
  contain(
    &read(&firearms, "wpn_groza"),
    &["hud = wpn_groza_hud_with_launcher", "secondary = wpn_groza_launcher"],
  );
  contain(
    &read(&firearms, "wpn_groza_launcher"),
    &["hud = wpn_groza_hud_launcher", "speed = 76"],
  );
  contain(
    &read(&firearms, "wpn_addon_grenade_launcher"),
    &[
      "ammo = ammo_vog-25",
      "magazine_size = 1",
      "modes = single",
      "rate = 600",
      "is_automatic = true",
      "speed = 77",
      "is_drop_compensated = true",
      "flame = weapons\\grenade_flame",
      "shot = weapons.gp30_shoot",
      "reload = weapons.ak74_grenade",
      "switch_attack = weapons.ak74_switch",
    ],
  );
  contain(
    &text(&import, "weapons/attachments.ltx"),
    &["[weapon_attachment.wpn_addon_grenade_launcher]\nsecondary = wpn_addon_grenade_launcher"],
  );

  contain(
    &read(&huds, "wpn_ak74_hud"),
    &["bone = body", "idle.motion = idle\n", "aim_offset.position = 1, 0, 0"],
  );
  contain(
    &read(&huds, "wpn_ak74_hud_with_launcher"),
    &[
      "bone = body",
      "idle.motion = idle_fitted",
      "reload.motion = reload_empty_fitted",
      "switch_attack.motion = switch_off",
    ],
  );
  contain(
    &read(&huds, "wpn_ak74_hud_launcher"),
    &[
      "bone = barrel",
      "aim_offset.position = 2, 0, 0",
      "idle.motion = idle_launcher",
      "aim.motion = aim_launcher",
      "shot.motion = shot_launcher",
      "switch_attack.motion = switch_on",
    ],
  );
  assert!(
    !huds.contains("[weapon_hud.wpn_groza_hud]"),
    "nothing is drawn without its launcher"
  );
}
