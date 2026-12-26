use xrf_collections::BTreeSet;
use xrf_game_behaviour::CreatureStaggerDefinition;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_ltx::Section;

use crate::creature::creature_sections::CreatureSections;

/// How hits wear a creature section down until it staggers, as `CCustomMonster` reads its critical wounds.
pub(crate) struct CreatureStaggerImport;

impl CreatureStaggerImport {
  /// The key naming a stalker's section of body parts, each naming its section of bones.
  const PARTS_KEY: &'static str = "body_parts_section_id";

  /// A stalker's body parts beside the motions it staggers by unarmed, as the shipped library spells them.
  const STALKER_PARTS: [(&'static str, &'static str); 6] = [
    ("head", "norm_critical_hit_head_"),
    ("torso", "norm_critical_hit_torso_"),
    ("hand_left", "norm_critical_hit_hend_left_"),
    ("hand_right", "norm_critical_hit_hend_right_"),
    ("leg_left", "norm_critical_hit_legs_left_"),
    ("leg_right", "norm_critical_hit_legs_right_"),
  ];

  /// A monster's keys naming the section of bones of a body part beside those naming its motion.
  const MONSTER_PARTS: [(&'static str, &'static str); 3] = [
    ("critical_wound_bones_head", "critical_wound_anim_head"),
    ("critical_wound_bones_torso", "critical_wound_anim_torso"),
    ("critical_wound_bones_legs", "critical_wound_anim_legs"),
  ];

  /// Reads the stagger of creature section `name`; `None` for one that never does: naming no threshold, one below
  /// zero, or no bones.
  pub(crate) fn read(sections: &mut CreatureSections<'_>, name: &str, section: &Section) -> Option<WrittenDefinition> {
    let threshold: f32 = section
      .get_f32("critical_wound_threshold")
      .filter(|threshold| *threshold >= 0.0)?;
    let recovery: f32 = section.get_f32("critical_wound_decrease_quant").unwrap_or(0.0);
    let mut stagger: DefinitionWriter = DefinitionWriter::new::<CreatureStaggerDefinition>();
    // A bone two parts name is of the first.
    let mut covered: BTreeSet<String> = BTreeSet::new();
    let mut count: usize = 0;

    stagger.write("threshold", threshold);
    stagger.write("recovery", recovery);
    stagger.start_part("parts");

    let parts: Vec<(&Section, &str, &str)> = if section.contains_key(Self::PARTS_KEY) {
      let parts: &Section = sections.find_named(name, section, Self::PARTS_KEY, "it never staggers")?;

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
        stagger.write(&format!("{count}.bones"), bones.join(", "));
        stagger.write(&format!("{count}.motion"), motion);
      }
    }

    (count > 0).then(|| stagger.finish())
  }
}
