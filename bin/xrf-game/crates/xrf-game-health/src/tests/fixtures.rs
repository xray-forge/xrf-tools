use std::sync::Arc;

use xrf_game_config::{ConfigFile, ConfigIssues, SectionNames};
use xrf_game_definition::{DefinitionIssues, DefinitionLayer, DefinitionLoader, DefinitionSource};

use crate::config::creature_visual_config::CreatureVisualConfig;
use crate::config::health_configs::HealthConfigs;
use crate::config::rank_immunity::RankImmunity;
use crate::definition::armor_definitions::ArmorDefinitions;
use crate::definition::creature_health_definitions::CreatureHealthDefinitions;
use crate::definition::defined_creatures::DefinedCreatures;

/// The factors a stalker's rank weighs its hits by, the immunities and bone armour visuals name, and the sections
/// objects are made by.
pub(crate) const SYSTEM: &str = "
[ranks_properties]
immunities_novice_k = 1.2
immunities_experienced_k = 0.8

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

[stalker]
class = AI_STL_S

[actor]
class = S_ACTOR

[boar]
class = SM_BOARW

[dog]
class = SM_DOG_S

[box]
class = O_INVBOX
";

/// A stalker whose head counts four times, an actor whom radiation harms and hunger feeds or starves, a monster whose
/// hide stops weak rounds and whose condition grants a last chance, and one of a bare hide, all taking half a bullet.
pub(crate) const CREATURES: &str = "
[hit_immunities.creature]
fire_wound = 0.5

[creature_health.stalker.condition]
bleeding_rate = 0.1
bleeding_factor = 2
wound_healing_rate = 0.1
min_wound_size = 0.05
health_restore_rate = 0.001

[creature_health.stalker.hit_scales]
default.hit = 0.75
default.wound = 0.5
zones.1.bones = bip01_head
zones.1.hit = 4
zones.1.wound = 1

[creature_health.actor.condition]
bleeding_rate = 0.1
wound_healing_rate = 0.1
min_wound_size = 0.05
radiation_rate = 0.01
radiation_health_rate = 0.5
hunger.health_rate = 0.1
hunger.critical = 0.25
limp.begin = 0.1
limp.end = 0.2

[creature_health.boar.condition]
health_share = 0.5
killing_hit_threshold = 0.3
last_chance_health = 0.1
invulnerable_time = 1

[creature_health.boar.skin]
armor = 0.3
hit_fraction = 0.2

[creature_health.dog.skin]
hit_fraction = 0.1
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
  let (armors, armor_issues): (ArmorDefinitions, DefinitionIssues) = read_armors(ARMORS);
  let (healths, issues): (CreatureHealthDefinitions, DefinitionIssues) = read_healths(CREATURES);

  assert!(
    armor_issues.is_empty() && issues.is_empty(),
    "{armor_issues:?} {issues:?}"
  );

  let creatures: DefinedCreatures = DefinedCreatures::new(["stalker", "actor", "boar", "dog"].map(|name| {
    (
      String::from(name),
      healths.find(name, Some("creature")).expect("the health and immunities"),
    )
  }));
  let ranks: RankImmunity = RankImmunity::read(
    &mut system()
      .read_section(RankImmunity::SECTION, &mut ConfigIssues::default())
      .expect("the ranks"),
  );

  HealthConfigs::new(Arc::new(creatures), ranks, Arc::new(armors))
}

/// The armour `definitions` defines, with the issues its reading raised.
pub(crate) fn read_armors(definitions: &str) -> (ArmorDefinitions, DefinitionIssues) {
  let mut loader: DefinitionLoader = load(definitions);
  let armors: ArmorDefinitions = ArmorDefinitions::read(&mut loader, &SectionNames::of_system(Some(&system())));

  (armors, loader.finish())
}

/// The creature health and immunities `definitions` defines, with the issues their reading raised.
pub(crate) fn read_healths(definitions: &str) -> (CreatureHealthDefinitions, DefinitionIssues) {
  let mut loader: DefinitionLoader = load(definitions);
  let healths: CreatureHealthDefinitions = CreatureHealthDefinitions::read(&mut loader);

  (healths, loader.finish())
}

fn load(definitions: &str) -> DefinitionLoader {
  DefinitionLoader::new(&[DefinitionLayer {
    files: vec![DefinitionSource {
      path: String::from("definitions.ltx"),
      bytes: definitions.as_bytes().to_vec(),
    }],
  }])
}

/// What a visual of `user_data` gives its hits, with the issues its reading raised.
pub(crate) fn visual(user_data: &str) -> (CreatureVisualConfig, ConfigIssues) {
  let mut issues: ConfigIssues = ConfigIssues::default();
  let user_data: ConfigFile = ConfigFile::parse("visual", user_data).expect("parsed");
  let config: CreatureVisualConfig = CreatureVisualConfig::read(&system(), &user_data, &mut issues);

  (config, issues)
}
