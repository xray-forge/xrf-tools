use xrf_game_config::ConfigFile;

use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;

const SYSTEM: &str = "\
[grenade.f1]
$spawn = weapons\\f1
class = G_F1_S
destroy_time = 2500
detonation_threshold_hit = 200

[grenade_plain]
$spawn = weapons\\plain
class = G_F1_S
destroy_time = 3000

[bolt]
$spawn = weapons\\bolt
class = II_BOLT
destroy_time = 10000000

[grenade_dud]
$spawn = weapons\\dud
class = G_F1_S
hud = grenade_dud_hud
force_const = 10
";

#[test]
fn gives_a_flight_to_each_grenade_and_bolt_with_a_time_to_end_it() {
  let import: XrayDefinitionImport = XrayDefinitionImport::read(
    &ConfigFile::parse("system.ltx", SYSTEM).expect("the config"),
    &XrayConfigFiles::default(),
    None,
  )
  .expect("imported");
  let text: String = import
    .files
    .iter()
    .find(|file| file.path == "weapons/projectiles.ltx")
    .map(|file| file.text.replace("\r\n", "\n"))
    .expect("the projectiles");

  assert_eq!(
    text,
    "\
[projectile.grenade_f1]
radius = 0.05
spin = 450
detonation_power = 200

[projectile.grenade_f1.fuse]
time = 2.5

[projectile.grenade_plain]
radius = 0.05
spin = 450
detonation_power = 100

[projectile.grenade_plain.fuse]
time = 3

[projectile.bolt]
radius = 0.05
spin = 450

[projectile.bolt.fuse]
time = 10000
"
  );
  assert_eq!(
    import
      .files
      .iter()
      .flat_map(|file| file.text.lines())
      .filter(|line| line.starts_with("projectile = "))
      .collect::<Vec<&str>>(),
    [
      "projectile = grenade_f1",
      "projectile = grenade_plain",
      "projectile = bolt"
    ]
  );
  assert_eq!(
    import
      .notes
      .iter()
      .map(ToString::to_string)
      .filter(|note| note.starts_with("[grenade_dud]"))
      .collect::<Vec<String>>(),
    ["[grenade_dud] destroy_time: is no time above 0, so nobody throws it"],
    "the keys of a throw are not told of as well"
  );
  assert_eq!(import.issues.iter().count(), 0, "{:?}", import.issues);
}
