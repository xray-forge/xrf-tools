use xrf_collections::BTreeSet;
use xrf_game_contract::BodyZoneDefinition;
use xrf_game_definition::DefinitionWriter;

use crate::import::definition_text::DefinitionText;

/// Import of body zones, which X-Ray has none of: its armour and critical wounds of humans list the bones of the same
/// few groups again and again. Monsters have skeletons of their own, so their bones stay listed.
pub(crate) struct BodyZoneImport;

impl BodyZoneImport {
  /// File for body zones, under a tree's `definitions`.
  const PATH: &'static str = "game/body_zones.ltx";

  /// Zones of the human skeleton, with the bones that the outfits, the helmets and the critical wounds of Call of
  /// Pripyat group. `body` comes before the limbs it holds, as a group takes the first zones that fit.
  const HUMAN: [(&'static str, &'static [&'static str]); 8] = [
    (
      "head",
      &["bip01_neck", "bip01_head", "eyelid_1", "eye_left", "eye_right", "jaw_1"],
    ),
    (
      "body",
      &[
        "bip01_pelvis",
        "bip01_spine",
        "bip01_spine1",
        "bip01_spine2",
        "bip01_l_clavicle",
        "bip01_l_upperarm",
        "bip01_l_forearm",
        "bip01_l_hand",
        "bip01_r_clavicle",
        "bip01_r_upperarm",
        "bip01_r_forearm",
        "bip01_r_hand",
        "bip01_l_thigh",
        "bip01_l_calf",
        "bip01_l_foot",
        "bip01_r_thigh",
        "bip01_r_calf",
        "bip01_r_foot",
      ],
    ),
    (
      "torso",
      &["bip01_pelvis", "bip01_spine", "bip01_spine1", "bip01_spine2"],
    ),
    ("left_arm", &["bip01_l_clavicle", "bip01_l_upperarm", "bip01_l_forearm"]),
    (
      "right_arm",
      &["bip01_r_clavicle", "bip01_r_upperarm", "bip01_r_forearm"],
    ),
    (
      "hands",
      &[
        "bip01_l_hand",
        "bip01_l_finger0",
        "bip01_l_finger01",
        "bip01_l_finger02",
        "bip01_l_finger1",
        "bip01_l_finger11",
        "bip01_l_finger12",
        "bip01_l_finger2",
        "bip01_l_finger21",
        "bip01_l_finger22",
        "bip01_r_hand",
        "bip01_r_finger0",
        "bip01_r_finger01",
        "bip01_r_finger02",
        "bip01_r_finger1",
        "bip01_r_finger11",
        "bip01_r_finger12",
        "bip01_r_finger2",
        "bip01_r_finger21",
        "bip01_r_finger22",
      ],
    ),
    (
      "left_leg",
      &["bip01_l_thigh", "bip01_l_calf", "bip01_l_foot", "bip01_l_toe0"],
    ),
    (
      "right_leg",
      &["bip01_r_thigh", "bip01_r_calf", "bip01_r_foot", "bip01_r_toe0"],
    ),
  ];

  /// Writes every zone of the human skeleton.
  pub(crate) fn read_all() -> DefinitionText {
    let mut text: DefinitionText = DefinitionText::new(Self::PATH);

    for (name, bones) in Self::HUMAN {
      let mut zone: DefinitionWriter = DefinitionWriter::new::<BodyZoneDefinition>();

      zone.write("bones", bones.join(", "));
      text.push(name, &zone.finish());
    }

    text
  }

  /// Writes `bones` of a human into the group at `path` of `writer`: the zones they fill, and by name those left over.
  ///
  /// A zone is named only where the group has all of its bones, so the group covers the same bones as before.
  pub(crate) fn write_group(writer: &mut DefinitionWriter, path: &str, bones: &[&str]) {
    let mut left: BTreeSet<String> = bones.iter().map(|bone| bone.to_ascii_lowercase()).collect();
    let mut zones: Vec<&str> = Vec::new();

    for (name, held) in Self::HUMAN {
      if held.iter().all(|bone| left.contains(*bone)) {
        zones.push(name);

        for bone in held {
          left.remove(*bone);
        }
      }
    }

    let named: Vec<&str> = bones
      .iter()
      .copied()
      .filter(|bone| left.contains(&bone.to_ascii_lowercase()))
      .collect();

    for (field, names) in [("zones", zones), ("bones", named)] {
      if !names.is_empty() {
        writer.write(&format!("{path}.{field}"), names.join(", "));
      }
    }
  }
}
