use xrf_collections::BTreeSet;
use xrf_game_behaviour::CreatureStaggerDefinition;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};

use crate::body::body_zone_import::BodyZoneImport;
use crate::creature::creature_sections::CreatureSections;
use crate::import::config_section::ConfigSection;

/// Import of a creature's stagger, the critical wounds of `CCustomMonster`.
pub(crate) struct CreatureStaggerImport;

impl CreatureStaggerImport {
  /// Key naming a stalker's section of body parts, each of which names a section of bones.
  const PARTS_KEY: &'static str = "body_parts_section_id";

  /// Body parts of a stalker, each with its unarmed stagger motion, spelled as in the shipped motion library.
  const STALKER_PARTS: [(&'static str, &'static str); 6] = [
    ("head", "norm_critical_hit_head_"),
    ("torso", "norm_critical_hit_torso_"),
    ("hand_left", "norm_critical_hit_hend_left_"),
    ("hand_right", "norm_critical_hit_hend_right_"),
    ("leg_left", "norm_critical_hit_legs_left_"),
    ("leg_right", "norm_critical_hit_legs_right_"),
  ];

  /// Keys of a monster's body parts: the section of bones and the motion.
  const MONSTER_PARTS: [(&'static str, &'static str); 3] = [
    ("critical_wound_bones_head", "critical_wound_anim_head"),
    ("critical_wound_bones_torso", "critical_wound_anim_torso"),
    ("critical_wound_bones_legs", "critical_wound_anim_legs"),
  ];

  /// Reads the stagger of creature section `name`.
  ///
  /// Returns `None` when it never staggers: its threshold is missing or below zero, or it names no bones.
  pub(crate) fn read(
    sections: &mut CreatureSections<'_>,
    name: &str,
    section: ConfigSection<'_>,
  ) -> Option<WrittenDefinition> {
    let threshold: f32 = section
      .get_f32("critical_wound_threshold")
      .filter(|threshold| *threshold >= 0.0)?;
    let recovery: f32 = section.get_f32("critical_wound_decrease_quant").unwrap_or(0.0);
    let mut stagger: DefinitionWriter = DefinitionWriter::new::<CreatureStaggerDefinition>();
    // A bone named by two parts belongs to the first.
    let mut covered: BTreeSet<String> = BTreeSet::new();
    let mut count: usize = 0;

    stagger.write("threshold", threshold);
    stagger.write("recovery", recovery);
    stagger.start_part("parts");

    let is_human: bool = section.contains_key(Self::PARTS_KEY);
    let parts: Vec<(ConfigSection<'_>, &str, &str)> = if is_human {
      let parts: ConfigSection<'_> = sections.find_named(name, section, Self::PARTS_KEY, "it never staggers")?;

      Self::STALKER_PARTS
        .iter()
        .map(|(bones, motion)| (parts, *bones, *motion))
        .collect()
    } else {
      Self::MONSTER_PARTS
        .iter()
        .filter_map(|(bones, motion)| Some((section, *bones, section.get(motion)?.trim())))
        .collect()
    };

    for (part, key, motion) in parts {
      let Some(bones) = sections.find_named(name, part, key, "it staggers by no motion there") else {
        continue;
      };
      let mut bones: Vec<String> = bones.iter().map(|(bone, _)| bone.to_ascii_lowercase()).collect();

      bones.sort_unstable();
      bones.retain(|bone| covered.insert(bone.clone()));

      if !bones.is_empty() {
        count += 1;

        if is_human {
          let bones: Vec<&str> = bones.iter().map(String::as_str).collect();

          BodyZoneImport::write_group(&mut stagger, &count.to_string(), &bones);
        } else {
          stagger.write(&format!("{count}.bones"), bones.join(", "));
        }

        stagger.write(&format!("{count}.motion"), motion);
      }
    }

    (count > 0).then(|| stagger.finish())
  }
}
