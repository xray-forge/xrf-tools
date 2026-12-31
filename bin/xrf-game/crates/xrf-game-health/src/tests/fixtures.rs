use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_definition::{DefinitionIssues, DefinitionLayer, DefinitionSource};
use xrf_game_attributes::{AttributeDefinition, AttributeId, AttributeRange, AttributeRegistry};
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_contract::fixtures::damage_type_fixtures::damage_types;
use xrf_game_contract::fixtures::reference_fixtures::refer_to_all;
use xrf_game_contract::{BodyZoneDefinition, BodyZones, CreatureType, DamageTypeId, DamageTypes};
use xrf_game_definition::{DefinitionKinds, DefinitionLoader};
use xrf_game_objects::EntityName;

use crate::config::health_configs::HealthConfigs;
use crate::config::rank_immunity::RankImmunity;
use crate::damage::damage_rule::DamageRule;
use crate::damage::damage_rules::DamageRules;
use crate::definition::armor_definition::ArmorDefinition;
use crate::definition::armor_definitions::ArmorDefinitions;
use crate::definition::armor_rule::ArmorRule;
use crate::definition::creature_health_definition::CreatureHealthDefinition;
use crate::definition::creature_health_definitions::CreatureHealthDefinitions;
use crate::definition::creature_visual_definition::CreatureVisualDefinition;
use crate::definition::damage_type_values::DamageTypeValues;
use crate::definition::defined_creatures::DefinedCreatures;
use crate::definition::defined_visual::DefinedVisual;
use crate::definition::defined_visuals::DefinedVisuals;
use crate::definition::hit_immunities::HitImmunities;

/// Rank factors and object sections.
pub(crate) const SYSTEM: &str = "
[ranks_properties]
immunities_novice_k = 1.2
immunities_experienced_k = 0.8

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

/// Four creatures that all take half of a bullet: a stalker whose head counts four times, an actor that radiation and
/// hunger affect, a monster with a hide and a last chance, and a creature with a bare hide.
pub(crate) const CREATURES: &str = "
[hit_immunities.creature]
factors.bullet = 0.5

[creature_health.stalker.condition]
bleeding_rate = 0.1
bleeding_factor = 2
wound_healing_rate = 0.1
min_wound_size = 0.05
health_restore_rate = 0.001

[creature_health.stalker.hit_scales]
default.hit = 0.75
default.wound = 0.5
groups.1.bones = bip01_head
groups.1.hit = 4
groups.1.wound = 1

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

/// A vest over the spine that bullets and blows wear, a vest with bands of piercing, and a helmet without wear.
pub(crate) const ARMORS: &str = "
[armor.vest_outfit]
bullets.hit_fraction = 0.4
bullets.piercing_scale = 0.8
bullets.plates.1.bones = bip01_spine
bullets.plates.1.armor = 0.5
protection.burn = 0.1
protection.cut = 0.3
protection.impact = 0.2
wear.bullet = 0.5
wear.impact = 0.1

[armor.jurko_outfit]
bullets.hit_fraction = 0.4
bullets.plates.1.bones = bip01_spine
bullets.plates.1.armor = 0.5
bullets.piercing_bands.margin = 0.5
bullets.piercing_bands.stopped_factor = 0.5
wear.bullet = 0.5

[armor.bare_helmet]
bullets.hit_fraction = 0.5
bullets.plates.1.bones = bip01_head
bullets.plates.1.armor = 0.6
";

/// Visual whose definition gives immunities and a vest on its spine.
pub(crate) const VEST_VISUAL: &str = "actors\\Stalker_Vest\\stalker_vest_1";

/// Definition of [`VEST_VISUAL`], whose vest entities also wear.
pub(crate) const VISUALS: &str = "
[creature_visual.actors.stalker_vest.stalker_vest_1]
immunities = light
armor = visual_vest

[hit_immunities.light]
factors.bullet = 0.25

[armor.visual_vest]
bullets.hit_fraction = 0.2
bullets.piercing_scale = 0.5
bullets.plates.1.bones = bip01_spine
bullets.plates.1.armor = 0.3
";

pub(crate) fn system() -> ConfigFile {
  ConfigFile::parse("system.ltx", SYSTEM).expect("parsed")
}

/// Attributes of the tests: the built-in ones, an immunity to bullets, a protection from them and from radiation, and
/// both of burns and of frost.
pub(crate) fn attributes() -> AttributeRegistry {
  let mut attributes: AttributeRegistry = AttributeRegistry::default();

  for (name, range) in [
    ("immunity_bullet", AttributeRange::NON_NEGATIVE),
    ("protection_radiation", AttributeRange::ANY),
    ("protection_bullet", AttributeRange::ANY),
    ("immunity_burn", AttributeRange::NON_NEGATIVE),
    ("protection_burn", AttributeRange::ANY),
    ("immunity_frost", AttributeRange::NON_NEGATIVE),
    ("protection_frost", AttributeRange::ANY),
  ] {
    attributes.declare(AttributeDefinition::configured(
      name,
      "An attribute of a damage type",
      range,
    ));
  }

  attributes
}

pub(crate) fn find_attribute(name: &str) -> AttributeId {
  attributes().find(name).expect("an attribute")
}

/// Damage types of the tests, with the rules of X-Ray's hit types, and one that armour does not answer.
pub(crate) fn damage_rules() -> DamageRules {
  let attributes: AttributeRegistry = attributes();
  let mut names: Vec<String> = damage_types().iter().map(|(_, name)| String::from(name)).collect();

  names.push(String::from("hunger"));

  let names: DamageTypes = DamageTypes::new(names);

  DamageRules::new(names.iter().map(|(id, name)| DamageRule {
    id,
    name: String::from(name),
    derives_from: None,
    armor: match name {
      "bullet" => ArmorRule::Plates,
      "hunger" => ArmorRule::None,
      _ => ArmorRule::Flat,
    },
    armor_share: if matches!(name, "cut" | "impact" | "explosion") {
      1.0
    } else {
      0.1
    },
    takes_health: name != "radiation",
    takes_stamina: name != "radiation",
    fills: (name == "radiation").then_some(AttributeId::RADIATION),
    is_bone_scaled: matches!(name, "burn" | "cut" | "bullet"),
    opens_wound: matches!(name, "cut" | "bullet" | "explosion"),
    immunities: attributes.find(&format!("immunity_{name}")).into_iter().collect(),
    protections: attributes.find(&format!("protection_{name}")).into_iter().collect(),
  }))
}

pub(crate) fn find_damage_type(name: &str) -> DamageTypeId {
  find_rule(name).id
}

pub(crate) fn find_rule(name: &str) -> DamageRule {
  damage_rules().find(name).expect("a damage type").clone()
}

/// Returns the factor on the hits of one damage type, for the overrides of a scene to refer to.
pub(crate) fn immune_to(damage_type: &str, factor: f32) -> &'static DamageTypeValues {
  Box::leak(Box::new(DamageTypeValues::from(BTreeMap::from([(
    String::from(damage_type),
    factor,
  )]))))
}

pub(crate) fn configs() -> HealthConfigs {
  configs_of(
    damage_rules(),
    &format!("{CREATURES}{VISUALS}"),
    &format!("{ARMORS}{VISUALS}"),
  )
}

/// Reads the configs of a game with the damage types of `rules`, by which `creatures` and `armors` give their values.
pub(crate) fn configs_of(rules: DamageRules, creatures: &str, armors: &str) -> HealthConfigs {
  let (armors, armor_issues): (ArmorDefinitions, DefinitionIssues) = read_armors_by(armors, &rules);
  let (healths, issues): (CreatureHealthDefinitions, DefinitionIssues) = read_healths_by(creatures, &rules);

  assert!(
    armor_issues.is_empty() && issues.is_empty(),
    "{armor_issues:?} {issues:?}"
  );

  let creatures: DefinedCreatures = DefinedCreatures::new(
    [
      ("stalker", CreatureType::Stalker),
      ("actor", CreatureType::Actor),
      ("boar", CreatureType::Monster),
      ("dog", CreatureType::Monster),
    ]
    .map(|(name, r#type)| {
      (
        EntityName::new(name),
        healths
          .find(r#type, name, Some("creature"))
          .expect("the health and immunities"),
      )
    }),
  );
  let ranks: RankImmunity = RankImmunity::read(
    &mut system()
      .read_section(RankImmunity::SECTION, &mut ConfigIssues::default())
      .expect("the ranks"),
  );

  let visuals: DefinedVisuals = DefinedVisuals::new([(
    CreatureVisualDefinition::get_name_of(VEST_VISUAL),
    DefinedVisual {
      immunities: healths.find_immunities("light").cloned(),
      armor: armors.find("visual_vest").cloned(),
    },
  )]);

  HealthConfigs::new(rules, Arc::new(creatures), Arc::new(visuals), ranks, Arc::new(armors))
}

/// Reads the armour in `definitions`, each worn by an entity of its name, and returns it with the issues.
pub(crate) fn read_armors(definitions: &str) -> (ArmorDefinitions, DefinitionIssues) {
  read_armors_by(definitions, &damage_rules())
}

/// Returns the issues of the armour in `definitions`, which may name the damage types of `rules`.
pub(crate) fn list_armor_issues(definitions: &str, rules: &DamageRules) -> DefinitionIssues {
  read_armors_by(definitions, rules).1
}

fn read_armors_by(definitions: &str, rules: &DamageRules) -> (ArmorDefinitions, DefinitionIssues) {
  let mut loader: DefinitionLoader = load(definitions);
  let visuals: BTreeMap<String, CreatureVisualDefinition> = loader.read();
  let zones: BodyZones = BodyZones::read(&mut loader);
  let armors: ArmorDefinitions =
    ArmorDefinitions::read(&mut loader, &refer_to_all(definitions), &visuals, &zones, rules);

  (armors, finish(loader, rules))
}

/// Reads the creature health and immunities in `definitions`, and returns them with the issues.
pub(crate) fn read_healths(definitions: &str) -> (CreatureHealthDefinitions, DefinitionIssues) {
  read_healths_by(definitions, &damage_rules())
}

fn read_healths_by(definitions: &str, rules: &DamageRules) -> (CreatureHealthDefinitions, DefinitionIssues) {
  let mut loader: DefinitionLoader = load(definitions);
  let zones: BodyZones = BodyZones::read(&mut loader);
  let healths: CreatureHealthDefinitions = CreatureHealthDefinitions::read(&mut loader, &zones);

  (healths, finish(loader, rules))
}

/// Returns the issues of `loader`, whose definitions may name the damage types of `rules`.
fn finish(loader: DefinitionLoader, rules: &DamageRules) -> DefinitionIssues {
  let declared: String = rules
    .iter()
    .map(|rule| format!("[damage_type.{}]\n", rule.name))
    .collect();

  loader.with_others(load(&declared).collect_names()).finish()
}

fn load(definitions: &str) -> DefinitionLoader {
  DefinitionLoader::new(
    DefinitionKinds::default()
      .with::<BodyZoneDefinition>()
      .with::<ArmorDefinition>()
      .with::<CreatureHealthDefinition>()
      .with::<HitImmunities>()
      .with::<CreatureVisualDefinition>(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("definitions.ltx"),
        bytes: definitions.as_bytes().to_vec(),
      }],
    }],
  )
}
