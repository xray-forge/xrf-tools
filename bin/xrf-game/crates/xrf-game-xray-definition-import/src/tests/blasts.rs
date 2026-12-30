use xrf_game_config::ConfigFile;

use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;

const SYSTEM: &str = "\
[grenade_f1]
$spawn = weapons\\f1
class = G_F1_S
blast = 3
blast_r = 6
blast_impulse = 150
up_throw_factor = 1.2
hit_type_blast = explosion

[grenade_smoke]
$spawn = weapons\\smoke
class = G_F1_S
blast = 1
blast_r = 0
hit_type_blast = explosion

[gas.tank]
$spawn = physics\\tank
class = O_PHYS_S
blast = 1
blast_r = 3
blast_impulse = 1OO
hit_type_blast = Light_Burn

[dud]
$spawn = physics\\dud
class = O_PHYS_S
blast_r = 5
hit_type_blast = noise

[silent.dud]
$spawn = physics\\silent
class = O_PHYS_S
blast_r = 5
";

#[test]
fn gives_a_blast_to_each_entity_with_a_reach_and_a_hit_type_of_xray() {
  let import: XrayDefinitionImport = XrayDefinitionImport::read(
    &ConfigFile::parse("system.ltx", SYSTEM).expect("the config"),
    &XrayConfigFiles::default(),
    None,
  )
  .expect("imported");
  let text: String = import
    .files
    .iter()
    .find(|file| file.path == "weapons/blasts.ltx")
    .map(|file| file.text.replace("\r\n", "\n"))
    .expect("the blasts");

  assert_eq!(
    text,
    "\
[blast.grenade_f1]
radius = 6
power = 3
impulse = 150
up_throw = 1.2
damage_type = explosion

[blast.gas_tank]
radius = 3
power = 1
impulse = 1
damage_type = burn
"
  );
  assert_eq!(
    import
      .files
      .iter()
      .flat_map(|file| file.text.lines())
      .filter(|line| line.starts_with("blast = "))
      .collect::<Vec<&str>>(),
    ["blast = grenade_f1", "blast = gas_tank"]
  );
  assert_eq!(
    import.notes.iter().map(ToString::to_string).collect::<Vec<String>>(),
    [
      "[gas.tank] up_throw_factor: is missing, so it is written as 0",
      "[dud] hit_type_blast: is no hit type, so it does not explode",
      "[silent.dud] hit_type_blast: is missing, so it does not explode",
      "[gas.tank] blast_impulse: '1OO' is no number, and is imported as 1, which X-Ray reads of it",
    ]
  );
  assert_eq!(import.issues.iter().count(), 0, "{:?}", import.issues);
}
