use xrf_game_config::{ConfigFile, ConfigIssues};

use crate::config::creature_visual_config::CreatureVisualConfig;
use crate::config::health_configs::HealthConfigs;

/// A stalker whose rank weighs its hits, whose head counts four times, and a monster whose hide stops weak rounds and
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

[stalker]
class = AI_STL_S
immunities_sect = creature_immunities
condition_sect = stalker_condition
damage = stalker_damage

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
  HealthConfigs::read(&system())
}

/// What a visual of `user_data` gives its hits, with the issues its reading raised.
pub(crate) fn visual(user_data: &str) -> (CreatureVisualConfig, ConfigIssues) {
  let mut issues: ConfigIssues = ConfigIssues::default();
  let user_data: ConfigFile = ConfigFile::parse("visual", user_data).expect("parsed");
  let config: CreatureVisualConfig = CreatureVisualConfig::read((&system(), &user_data), &mut issues);

  (config, issues)
}
