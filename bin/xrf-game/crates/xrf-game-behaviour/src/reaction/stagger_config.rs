use serde::Serialize;
use xrf_collections::HashMap;
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};

/// How hits wear a creature section down until it staggers, and the motion it staggers by for each bone struck.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub(crate) struct StaggerConfig {
  /// Power of hits that has it stagger (`critical_wound_threshold`).
  pub(crate) threshold: f32,
  /// Power it gets over a second (`critical_wound_decrease_quant`).
  pub(crate) recovery: f32,
  /// What the names of the motions begin with, by bone; a number ends each.
  pub(crate) motions: HashMap<String, String>,
}

impl StaggerConfig {
  const THRESHOLD_KEY: &'static str = "critical_wound_threshold";

  const RECOVERY_KEY: &'static str = "critical_wound_decrease_quant";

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

  /// Reads how section `name` of `system` staggers; `None` for one that never does: naming no threshold, one below
  /// zero, or no bones.
  pub(crate) fn read(system: &ConfigFile, name: &str, issues: &mut ConfigIssues) -> Option<Self> {
    let mut section: ConfigReader<'_, '_> = system.read_section(name, issues)?;
    let threshold: f32 = section
      .read(Self::THRESHOLD_KEY)
      .filter(|threshold| *threshold >= 0.0)?;
    let recovery: f32 = section.read_or(Self::RECOVERY_KEY, 0.0);
    let parts: Option<String> = section.get_text(Self::PARTS_KEY).map(String::from);
    let monster: Vec<(String, String)> = Self::MONSTER_PARTS
      .iter()
      .filter_map(|(bones, motion)| {
        // Its number ends the name, as a monster's chain is one motion.
        Some((
          String::from(section.get_text(bones)?),
          String::from(section.get_text(motion)?),
        ))
      })
      .collect();
    let parts: Vec<(String, String)> = match parts {
      Some(parts) => {
        let parts: ConfigReader<'_, '_> = system.require_section(&parts, issues)?;

        Self::STALKER_PARTS
          .iter()
          .filter_map(|(part, motion)| Some((String::from(parts.get_text(part)?), String::from(*motion))))
          .collect()
      }
      None => monster,
    };
    let mut motions: HashMap<String, String> = HashMap::new();

    for (bones, motion) in parts {
      if let Some(bones) = system.require_section(&bones, issues) {
        // A bone two parts name is of the first.
        for bone in bones.get_keys() {
          motions
            .entry(bone.to_ascii_lowercase())
            .or_insert_with(|| motion.clone());
        }
      }
    }

    (!motions.is_empty()).then_some(Self {
      threshold,
      recovery,
      motions,
    })
  }
}
