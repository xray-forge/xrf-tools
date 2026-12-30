use xrf_game_config::ConfigFile;

use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;

const SYSTEM: &str = "\
[novice_outfit]
class = E_STLK
immunities_sect = novice_immunities
bones_koeff_protection = suit_bones
hit_fraction_actor = 0.75
burn_protection = 0.0250
shock_protection = 0.0
chemical_burn_protection = 0
radiation_protection = 0
telepatic_protection = 0
wound_protection = 0.1
strike_protection = 0
explosion_protection = 0

[novice_immunities]
burn_immunity = 0.05
shock_immunity = 0
chemical_burn_immunity = 0
radiation_immunity = 0
telepatic_immunity = 0
wound_immunity = 0
fire_wound_immunity = 0.02
strike_immunity = 0
explosion_immunity = 0

[suit_bones]
bip01_pelvis = 1.0, 0.05
bip01_head = 1.0, -1
bip01_neck = 1.0, 0.3
bip01_spine = 1.0, 0.05

[plated_outfit]
class = E_STLK
immunities_sect = novice_immunities
bones_koeff_protection = plated_bones
hit_fraction_actor = 0.75
burn_protection = 0
shock_protection = 0
chemical_burn_protection = 0
radiation_protection = 0
telepatic_protection = 0
wound_protection = 0
strike_protection = 0
explosion_protection = 0

[plated_bones]
bip01_pelvis = 1.0, 0.05
bip01_spine = 1.0, 0.05
Bip01_Spine1 = 1.0, 0.05
bip01_spine2 = 1.0, 0.05
bip01_head = 1.0, 0.05
bip01_l_hand = 1.0, 0.3

[helm.dotted]
class = E_HLMET
use_condition = false
immunities_sect = novice_immunities
hit_fraction_actor = 0.5
burn_protection = 0
shock_protection = 0
chemical_burn_protection = 0
radiation_protection = 0
telepatic_protection = 0
wound_protection = 0
strike_protection = 0
explosion_protection = 0

[helmet]
class = E_HLMET
immunities_sect = missing
burn_protection = 0
shock_protection = 0
chemical_burn_protection = 0
radiation_protection = 0
telepatic_protection = 0
wound_protection = 0
strike_protection = 0
";

#[test]
fn writes_a_plate_for_each_armour_and_what_hits_wear() {
  let import: XrayDefinitionImport = XrayDefinitionImport::read(
    &ConfigFile::parse("system.ltx", SYSTEM).expect("the config"),
    &XrayConfigFiles::default(),
    None,
  )
  .expect("imported");
  let file: String = import
    .files
    .iter()
    .find(|file| file.path == "equipment/armor.ltx")
    .map(|file| file.text.replace("\r\n", "\n"))
    .expect("the armour");

  assert_eq!(
    file,
    "\
[armor.novice_outfit]
bullets.hit_fraction = 0.75
bullets.plates.1 = { bones = [bip01_pelvis, bip01_spine], armor = 0.05 }
bullets.plates.2 = { bones = [bip01_neck], armor = 0.3 }

[armor.novice_outfit.protection]
burn = 0.025
cut = 0.1

[armor.novice_outfit.wear]
burn = 0.05
bullet = 0.02

[armor.plated_outfit]
bullets.hit_fraction = 0.75
bullets.plates.1 = { zones = [torso], bones = [bip01_head], armor = 0.05 }
bullets.plates.2 = { bones = [bip01_l_hand], armor = 0.3 }

[armor.plated_outfit.wear]
burn = 0.05
bullet = 0.02

[armor.helm_dotted]
bullets.hit_fraction = 0.5

[armor.helmet]
bullets.hit_fraction = 1

[armor.helmet.wear]
burn = 1
shock = 1
chemical = 1
radiation = 1
psychic = 1
cut = 1
bullet = 1
impact = 1
explosion = 1
"
  );
  assert_eq!(
    import.notes.iter().map(ToString::to_string).collect::<Vec<String>>(),
    [
      "[helmet] hit_fraction_actor: is missing, so it is written as 1",
      "[helmet] explosion_protection: is missing, so it is written as 0",
      "[helmet] immunities_sect: names no section, so every hit wears it whole",
      "[helm.dotted]: nothing is imported of immunities_sect",
    ]
  );
}
