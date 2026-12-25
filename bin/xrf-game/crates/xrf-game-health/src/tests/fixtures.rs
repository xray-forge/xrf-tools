use std::sync::Arc;

use xrf_game_config::{ConfigFile, ConfigIssues, SectionNames};
use xrf_game_definition::{DefinitionIssues, DefinitionLayer, DefinitionLoader, DefinitionSource};

use crate::config::creature_visual_config::CreatureVisualConfig;
use crate::config::health_configs::HealthConfigs;
use crate::definition::armor_definitions::ArmorDefinitions;

/// A stalker whose rank weighs its hits, whose head counts four times, an actor whom radiation harms and hunger feeds
/// or starves, and a monster whose hide stops weak rounds and
/// whose condition grants a last chance.
pub(crate) const SYSTEM: &str = "
[ranks_properties]
immunities_novice_k = 1.2
immunities_experienced_k = 0.8

[creature_immunities]
burn_immunity = 1
shock_immunity = 1
chemical_burn_immunity = 1
radiation_immunity = 1
telepatic_immunity = 1
wound_immunity = 1
fire_wound_immunity = 0.5
strike_immunity = 1
explosion_immunity = 1

[light_immunities]
burn_immunity = 1
shock_immunity = 1
chemical_burn_immunity = 1
radiation_immunity = 1
telepatic_immunity = 1
wound_immunity = 1
fire_wound_immunity = 0.25
strike_immunity = 1
explosion_immunity = 1

[vest_protection]
hit_fraction_npc = 0.2
ap_scale = 0.5
default = 1, 0
bip01_spine = 1, 0.3, 1

[stalker_damage]
default = 0.75, -1, 0.5
bip01_head = 4, -1, 1

[stalker_condition]
health_hit_part = 1
bleeding_v = 0.1
bleed_speed_k = 2
wound_incarnation_v = 0.1
min_wound_size = 0.05
health_restore_v = 0.001
radiation_v = 0
radiation_health_v = 0
; Read for the actor alone, as X-Ray reads them.
satiety_health_v = 0.1
satiety_critical = 0

[stalker]
class = AI_STL_S
immunities_sect = creature_immunities
condition_sect = stalker_condition
damage = stalker_damage

[actor_condition]
health_hit_part = 1
bleeding_v = 0.1
wound_incarnation_v = 0.1
min_wound_size = 0.05
radiation_v = 0.01
radiation_health_v = 0.5
satiety_health_v = 0.1
satiety_critical = 0.25
limping_health_begin = 0.1
limping_health_end = 0.2

[actor]
class = S_ACTOR
immunities_sect = creature_immunities
condition_sect = actor_condition

[boar_protections]
skin_armor = 0.3
hit_fraction_monster = 0.2

[boar]
class = SM_BOARW
immunities_sect = creature_immunities
protections_sect = boar_protections
health_hit_part = 0.5
killing_hit_treshold = 0.3
last_chance_health = 0.1
invulnerable_time = 1000

[dog]
class = SM_DOG_S
immunities_sect = creature_immunities
health_hit_part = 1

[box]
class = O_INVBOX
immunities_sect = creature_immunities

";

/// A vest over the spine that bullets and blows wear, another weighing bullets by bands of piercing, and a helmet
/// nothing wears.
pub(crate) const ARMORS: &str = "
[armor.vest_outfit]
bullets.hit_fraction = 0.4
bullets.piercing_scale = 0.8
bullets.plates.1.bones = bip01_spine
bullets.plates.1.armor = 0.5
protection.burn = 0.1
protection.wound = 0.3
protection.strike = 0.2
wear.fire_wound = 0.5
wear.strike = 0.1

[armor.jurko_outfit]
bullets.hit_fraction = 0.4
bullets.plates.1.bones = bip01_spine
bullets.plates.1.armor = 0.5
bullets.piercing_bands.margin = 0.5
bullets.piercing_bands.stopped_factor = 0.5
wear.fire_wound = 0.5

[armor.bare_helmet]
bullets.hit_fraction = 0.5
bullets.plates.1.bones = bip01_head
bullets.plates.1.armor = 0.6
";

/// A stalker visual's user data naming its immunities and a vest on its spine.
pub(crate) const VEST_VISUAL: &str = "
[immunities]
immunities_sect = light_immunities

[bone_protection]
bones_protection_sect = vest_protection
";

pub(crate) fn system() -> ConfigFile {
  ConfigFile::parse("system.ltx", SYSTEM).expect("parsed")
}

pub(crate) fn configs() -> HealthConfigs {
  let (armors, issues): (ArmorDefinitions, DefinitionIssues) = read_armors(ARMORS);

  assert!(issues.is_empty(), "{issues:?}");

  HealthConfigs::read(&system(), Arc::new(armors))
}

/// The armour `definitions` defines, with the issues its reading raised.
pub(crate) fn read_armors(definitions: &str) -> (ArmorDefinitions, DefinitionIssues) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(&[DefinitionLayer {
    files: vec![DefinitionSource {
      path: String::from("outfits.ltx"),
      bytes: definitions.as_bytes().to_vec(),
    }],
  }]);
  let armors: ArmorDefinitions = ArmorDefinitions::read(&mut loader, &SectionNames::of_system(Some(&system())));

  (armors, loader.finish())
}

/// What a visual of `user_data` gives its hits, with the issues its reading raised.
pub(crate) fn visual(user_data: &str) -> (CreatureVisualConfig, ConfigIssues) {
  let mut issues: ConfigIssues = ConfigIssues::default();
  let user_data: ConfigFile = ConfigFile::parse("visual", user_data).expect("parsed");
  let config: CreatureVisualConfig = CreatureVisualConfig::read(&system(), &user_data, &mut issues);

  (config, issues)
}
