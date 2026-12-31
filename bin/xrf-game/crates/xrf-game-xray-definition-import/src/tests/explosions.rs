use xrf_game_config::ConfigFile;

use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;

const SYSTEM: &str = "\
[grenade_f1]
$spawn = weapons\\f1
class = G_F1_S
destroy_time = 2500
explode_particles = explosions\\explosion_01
snd_explode = weapons\\f1_explode
light_color = 1.9,1.4,0.5
light_range = 25.0
light_time = 0.85
blast = 3
blast_r = 6
blast_impulse = 150
up_throw_factor = 1.2
hit_type_blast = explosion
frags = 12
frags_r = 20
frag_hit = 0.3
frag_hit_impulse = 100
fragment_speed = 50
hit_type_frag = fire_wound

[grenade_smoke]
$spawn = weapons\\smoke
class = G_F1_S
destroy_time = 2500
blast = 1
blast_r = 0
hit_type_blast = explosion
frags = 0

[gas.tank]
$spawn = physics\\tank
class = O_PHYS_S
light_color = 1.9,1.4,0.5
light_range = 10
blast = 1
blast_r = 3
blast_impulse = 1OO
hit_type_blast = Light_Burn
frags = 5
frags_r = 15
fragment_speed = 0

[nail.bomb]
$spawn = physics\\nails
class = O_PHYS_S
blast_r = 0
frags = 30
frags_r = 8
frag_hit = 0.1
fragment_speed = 25
hit_type_frag = wound

[dud]
$spawn = physics\\dud
class = O_PHYS_S
blast_r = 5
hit_type_blast = noise
frags = 5
frags_r = 15
fragment_speed = 40

[silent.dud]
$spawn = physics\\silent
class = O_PHYS_S
blast_r = 5
";

#[test]
fn gives_an_explosion_to_each_entity_with_a_blast_or_fragments_of_a_hit_type_of_xray() {
  let import: XrayDefinitionImport = XrayDefinitionImport::read(
    &ConfigFile::parse("system.ltx", SYSTEM).expect("the config"),
    &XrayConfigFiles::default(),
    None,
  )
  .expect("imported");
  let text: String = import
    .files
    .iter()
    .find(|file| file.path == "weapons/explosions.ltx")
    .map(|file| file.text.replace("\r\n", "\n"))
    .expect("the explosions");

  assert_eq!(
    text,
    "\
[explosion.grenade_f1]
particles = explosions\\explosion_01
sound = weapons.f1_explode

[explosion.grenade_f1.light]
color = 1.9, 1.4, 0.5
range = 25
time = 0.85

[explosion.grenade_f1.blast]
radius = 6
power = 3
impulse = 150
up_throw = 1.2
damage_type = explosion

[explosion.grenade_f1.fragments]
count = 12
speed = 50
range = 20
power = 0.3
impulse = 100
armor_piercing = 1
damage_type = bullet

[explosion.gas_tank.blast]
radius = 3
power = 1
impulse = 1
damage_type = burn

[explosion.nail_bomb.fragments]
count = 30
speed = 25
range = 8
power = 0.1
armor_piercing = 1
damage_type = cut
"
  );
  assert_eq!(
    import
      .files
      .iter()
      .flat_map(|file| file.text.lines())
      .filter(|line| line.starts_with("explosion = "))
      .collect::<Vec<&str>>(),
    [
      "explosion = grenade_f1",
      "explosion = gas_tank",
      "explosion = nail_bomb"
    ]
  );
  assert_eq!(
    import.notes.iter().map(ToString::to_string).collect::<Vec<String>>(),
    [
      "[grenade_f1] hud: names no hud section, so nobody holds it",
      "[grenade_smoke] hud: names no hud section, so nobody holds it",
      "[gas.tank] fragment_speed: is not above 0, so it throws no fragments",
      "[gas.tank] light_color: has no whole colour, or no range and time above 0 beside it, so its explosion gives no \
       light",
      "[gas.tank] up_throw_factor: is missing, so it is written as 0",
      "[nail.bomb] frag_hit_impulse: is missing, so it is written as 0",
      "[dud] hit_type_blast: is no hit type, so its explosion has no blast",
      "[dud] hit_type_frag: is missing, so its explosion has no fragments",
      "[silent.dud] hit_type_blast: is missing, so its explosion has no blast",
      "[gas.tank] blast_impulse: '1OO' is no number, and is imported as 1, which X-Ray reads of it",
    ]
  );
  assert_eq!(import.issues.iter().count(), 0, "{:?}", import.issues);
}
