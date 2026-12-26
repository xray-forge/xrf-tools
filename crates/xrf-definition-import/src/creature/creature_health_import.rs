use xrf_ltx::Section;
use xrf_spawn::AlifeClass;

use crate::creature::bone_scale::BoneScale;
use crate::creature::creature_sections::CreatureSections;
use crate::creature::shared_definition::SharedDefinition;
use crate::import::definition_text::DefinitionText;

/// How a creature section takes hits, bleeds and heals, as `CEntityAlive::Load` and `CEntityCondition::LoadCondition`
/// read it.
pub(crate) struct CreatureHealthImport;

impl CreatureHealthImport {
  pub(crate) const KIND: &'static str = "creature_health";

  /// Reads the health of creature section `name` of `class`; `None` for one that names no immunities, or whose
  /// condition section holds no `health_hit_part`, both of which a living creature requires.
  pub(crate) fn read(
    sections: &mut CreatureSections<'_>,
    name: &str,
    section: &Section,
    class: &AlifeClass,
  ) -> Option<SharedDefinition> {
    section.get("immunities_sect")?;

    let condition_name: &str = section.get("condition_sect").map_or(name, str::trim);
    let condition: &Section = if section.contains_key("condition_sect") {
      sections.find_named(name, section, "condition_sect", "nothing harms it")?
    } else {
      section
    };
    let mut health: SharedDefinition = SharedDefinition::default();

    condition.get("health_hit_part")?;

    Self::read_condition(sections, condition_name, condition, &mut health);

    if *class == AlifeClass::SeActor {
      Self::read_actor(sections, condition_name, condition, &mut health);
    }

    if let Some(bones) = sections.find_named(name, section, "damage", "it is left out") {
      Self::read_bones(bones, &mut health);
    }

    if *class == AlifeClass::SeMonster {
      let hide: Option<&Section> = sections.find_named(name, section, "protections_sect", "it is left out");
      let read = |key: &str, fallback: f32| -> f32 { hide.and_then(|hide| hide.get_f32(key)).unwrap_or(fallback) };

      health.push_unless("skin", "armor", read("skin_armor", 0.0), &0.0);
      // Always written, as a creature with nothing under its hide has none.
      health.push("skin", "hit_fraction", read("hit_fraction_monster", 0.1));
    }

    Some(health)
  }

  /// Returns the name the health of `section` would take: its `damage` section's, less its `m_` and `_damage`; `None`
  /// for one of another form.
  pub(crate) fn get_name(section: &Section) -> Option<String> {
    let name: &str = section.get("damage")?.trim().strip_suffix("_damage")?;

    Some(DefinitionText::get_name(name.strip_prefix("m_").unwrap_or(name)))
  }

  /// Reads what hits, wounds and time do to it from `condition`, named `name`.
  fn read_condition(
    sections: &mut CreatureSections<'_>,
    name: &str,
    condition: &Section,
    health: &mut SharedDefinition,
  ) {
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

      health.push_unless("condition", field, value, &fallback);
    }

    for (field, key, scale, fallback) in [
      ("killing_hit_threshold", "killing_hit_treshold", 1.0, 0.0),
      ("last_chance_health", "last_chance_health", 1.0, 0.0),
      // Milliseconds become seconds.
      ("invulnerable_time", "invulnerable_time", 1000.0, 0.0),
      ("bleeding_factor", "bleed_speed_k", 1.0, 1.0),
      ("health_restore_rate", "health_restore_v", 1.0, 0.0),
    ] {
      if let Some(value) = condition.get_f32(key) {
        health.push_unless("condition", field, value / scale, &fallback);
      }
    }
  }

  /// Reads the hunger and the limp of `condition`, named `name`, which X-Ray reads for the actor alone, though other
  /// conditions hold their keys too.
  fn read_actor(sections: &mut CreatureSections<'_>, name: &str, condition: &Section, health: &mut SharedDefinition) {
    let health_rate: f32 = sections.require(name, condition, "satiety_health_v", 0.0);
    let critical: f32 = sections.require(name, condition, "satiety_critical", 0.0);

    health.push("condition", "hunger.health_rate", health_rate);
    health.push("condition", "hunger.critical", critical.clamp(0.0, 1.0));

    if let (Some(begin), Some(end)) = (
      condition.get_f32("limping_health_begin"),
      condition.get_f32("limping_health_end"),
    ) {
      health.push("condition", "limp.begin", begin);
      health.push("condition", "limp.end", end);
    }
  }

  /// Reads the zones of a `damage` section: bones that count alike together, those at its `default` line left out, a
  /// bone counting whole where there is no such line.
  fn read_bones(bones: &Section, health: &mut SharedDefinition) {
    let default: BoneScale = bones.get("default").map_or(BoneScale::WHOLE, BoneScale::parse);
    let mut zones: Vec<(BoneScale, Vec<&str>)> = Vec::new();

    health.push_unless("hit_scales", "default.hit", default.hit, &1.0);
    health.push_unless("hit_scales", "default.wound", default.wound, &1.0);

    for (bone, line) in bones {
      let scale: BoneScale = BoneScale::parse(line);

      if bone.eq_ignore_ascii_case("default") || scale == default {
        continue;
      }

      match zones.iter_mut().find(|(zone, _)| *zone == scale) {
        Some((_, covered)) => covered.push(bone),
        None => zones.push((scale, vec![bone])),
      }
    }

    for (index, (BoneScale { hit, wound }, covered)) in zones.into_iter().enumerate() {
      let zone: String = format!("zones.{}", index + 1);

      health.push("hit_scales", &format!("{zone}.bones"), covered.join(", "));
      health.push("hit_scales", &format!("{zone}.hit"), hit);
      health.push("hit_scales", &format!("{zone}.wound"), wound);
    }
  }
}
