use xray_spawn::AlifeClass;
use xrf_game_config::SectionNames;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_health::CreatureHealthDefinition;

use crate::creature::bone_scale::BoneScale;
use crate::creature::creature_sections::CreatureSections;
use crate::import::config_section::ConfigSection;

/// Import of a creature's health: hits, bleeding and healing, read as `CEntityAlive::Load` and
/// `CEntityCondition::LoadCondition` do.
pub(crate) struct CreatureHealthImport;

impl CreatureHealthImport {
  /// Keys the game reads of the actor's condition itself: its stamina and metabolism.
  const ACTOR_KEYS: [&'static str; 19] = [
    "accel_k",
    "alcohol_v",
    "cant_sprint_power_begin",
    "cant_sprint_power_end",
    "cant_walk_power_begin",
    "cant_walk_power_end",
    "jump_power",
    "jump_weight_power",
    "limping_power_begin",
    "limping_power_end",
    "max_walk_weight",
    "overweight_jump_k",
    "overweight_walk_k",
    "satiety_power_v",
    "satiety_v",
    "sprint_k",
    "stand_power",
    "walk_power",
    "walk_weight_power",
  ];

  /// Reads the health of creature section `name` of `class`.
  ///
  /// Returns `None` when the section names no immunities or its condition section has no `health_hit_part`, both of
  /// which a living creature requires.
  pub(crate) fn read(
    sections: &mut CreatureSections<'_>,
    name: &str,
    section: ConfigSection<'_>,
    class: &AlifeClass,
  ) -> Option<WrittenDefinition> {
    section.get("immunities_sect")?;

    let condition_name: &str = section.get("condition_sect").map_or(name, str::trim);
    let condition: ConfigSection<'_> = if section.contains_key("condition_sect") {
      sections.find_named(name, section, "condition_sect", "nothing harms it")?
    } else {
      section
    };
    let mut health: DefinitionWriter = DefinitionWriter::new::<CreatureHealthDefinition>();

    condition.get("health_hit_part")?;

    Self::read_condition(sections, condition_name, condition, &mut health);

    if *class == AlifeClass::SeActor {
      Self::read_actor(sections, condition_name, condition, &mut health);
    }

    if let Some(bones) = sections.find_named(name, section, "damage", "it is left out") {
      Self::read_bones(bones, &mut health);
    }

    if *class == AlifeClass::SeMonster {
      let hide: Option<ConfigSection<'_>> = sections.find_named(name, section, "protections_sect", "it is left out");
      let read = |key: &str, fallback: f32| -> f32 { hide.and_then(|hide| hide.get_f32(key)).unwrap_or(fallback) };

      health.start_part("skin");
      health.write("armor", read("skin_armor", 0.0));
      health.write("hit_fraction", read("hit_fraction_monster", 0.1));
    }

    Some(health.finish())
  }

  /// Returns the shared name of the health, from its `damage` section: `m_boar_damage` gives `boar`.
  ///
  /// Returns `None` for a name not ending in `_damage`.
  pub(crate) fn get_name(section: ConfigSection<'_>) -> Option<String> {
    let name: &str = section.get("damage")?.trim().strip_suffix("_damage")?;

    Some(SectionNames::get_name(name.strip_prefix("m_").unwrap_or(name)).into_owned())
  }

  /// Reads the condition section `condition`, named `name`: the effects of hits, wounds and time.
  fn read_condition(
    sections: &mut CreatureSections<'_>,
    name: &str,
    condition: ConfigSection<'_>,
    health: &mut DefinitionWriter,
  ) {
    health.start_part("condition");

    for (field, key, fallback) in [
      ("health_share", "health_hit_part", 1.0),
      ("stamina_share", "power_hit_part", 0.5),
      ("bleeding_rate", "bleeding_v", 0.0),
      ("wound_healing_rate", "wound_incarnation_v", 0.0),
      ("min_wound_size", "min_wound_size", 0.0),
      ("radiation_rate", "radiation_v", 0.0),
      ("radiation_health_rate", "radiation_health_v", 0.0),
    ] {
      let value: f32 = sections.require(name, condition, key, fallback);

      health.write(field, value);
    }

    for (field, value) in Self::read_last_chance(Some(condition)) {
      health.write(field, value);
    }

    for (field, key, fallback) in [
      ("bleeding_factor", "bleed_speed_k", 1.0),
      ("health_restore_rate", "health_restore_v", 0.0),
    ] {
      health.write(field, condition.get_f32(key).unwrap_or(fallback));
    }
  }

  /// Reads the fields of the last chance from `section`. A key left out is 0, as is every key without a section, and a
  /// health of 0 spares nobody.
  pub(crate) fn read_last_chance(section: Option<ConfigSection<'_>>) -> [(&'static str, f32); 3] {
    [
      ("killing_hit_threshold", "killing_hit_treshold", 1.0),
      ("last_chance_health", "last_chance_health", 1.0),
      // The config gives milliseconds, the definition takes seconds.
      ("invulnerable_time", "invulnerable_time", 1000.0),
    ]
    .map(|(field, key, scale)| {
      let value: Option<f32> = section.and_then(|section| section.get_f32(key));

      (field, value.unwrap_or_default() / scale)
    })
  }

  /// Reads the hunger and limp of `condition`, named `name`.
  ///
  /// X-Ray reads them for the actor alone, though other conditions have the keys too.
  fn read_actor(
    sections: &mut CreatureSections<'_>,
    name: &str,
    condition: ConfigSection<'_>,
    health: &mut DefinitionWriter,
  ) {
    condition.skip(&Self::ACTOR_KEYS);

    let health_rate: f32 = sections.require(name, condition, "satiety_health_v", 0.0);
    let critical: f32 = sections.require(name, condition, "satiety_critical", 0.0);

    health.write("hunger.health_rate", health_rate);
    health.write("hunger.critical", critical.clamp(0.0, 1.0));

    if let (Some(begin), Some(end)) = (
      condition.get_f32("limping_health_begin"),
      condition.get_f32("limping_health_end"),
    ) {
      health.write("limp.begin", begin);
      health.write("limp.end", end);
    }
  }

  /// Reads the groups of a `damage` section, one for the bones of each pair of scales, without those at its `default`
  /// line.
  ///
  /// Without a `default` line, other bones take the whole hit.
  fn read_bones(bones: ConfigSection<'_>, health: &mut DefinitionWriter) {
    let default: BoneScale = bones.get("default").map_or(BoneScale::WHOLE, BoneScale::parse);
    let mut groups: Vec<(BoneScale, Vec<&str>)> = Vec::new();

    health.start_part("hit_scales");
    health.write("default.hit", default.hit);
    health.write("default.wound", default.wound);

    for (bone, line) in bones.iter() {
      let scale: BoneScale = BoneScale::parse(line);

      if bone.eq_ignore_ascii_case("default") || scale == default {
        continue;
      }

      match groups.iter_mut().find(|(group, _)| *group == scale) {
        Some((_, covered)) => covered.push(bone),
        None => groups.push((scale, vec![bone])),
      }
    }

    for (index, (BoneScale { hit, wound }, covered)) in groups.into_iter().enumerate() {
      let group: String = format!("groups.{}", index + 1);

      health.write(&format!("{group}.bones"), covered.join(", "));
      health.write(&format!("{group}.hit"), hit);
      health.write(&format!("{group}.wound"), wound);
    }
  }
}
