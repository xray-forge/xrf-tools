//! Launchers, the rounds they take and the projectiles those launch.

use xrf_game_config::ConfigFile;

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
  let (grenades, rockets) = firearms.split_once("\n[weapon.wpn_rpg7]").expect("both launchers");

  assert!(!firearms.contains(".bullet]"), "{firearms}");

  for (launcher, lines) in [
    (
      grenades,
      &[
        "modes = single",
        "is_by_round = true",
        "[weapon.wpn_rg-6.launch]\nspeed = 32\nis_drop_compensated = true",
      ][..],
    ),
    (
      rockets,
      &[
        "modes = single",
        "[weapon.wpn_rpg7.launch]\nspeed = 5\n",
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
