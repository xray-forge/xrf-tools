use serde::Serialize;
use xrf_skeleton::{SkeletonMotionBank, SkeletonMotionFlag};

/// One part of a bank's partition, and what plays on it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveOmfPart {
  pub name: String,
  /// Bones the part drives, in the order it lists them.
  pub bones: Vec<String>,
  /// Cycles this bank routes to the part, which is what makes it more than a name.
  pub cycles: usize,
}

impl ArchiveOmfPart {
  /// Every part of a bank's partition, each counting the cycles that name it.
  pub fn of_all(bank: &SkeletonMotionBank) -> Vec<Self> {
    bank
      .parts
      .iter()
      .enumerate()
      .map(|(index, part)| Self {
        name: part.name.clone(),
        bones: part.list_bone_names().map(String::from).collect(),
        cycles: bank
          .motions
          .iter()
          .map(|motion| &motion.definition)
          .filter(|definition| {
            // An effect's index is a bone rather than a part, so counting it here would credit the part sharing its
            // number with animations that never play on it.
            !SkeletonMotionFlag::Fx.is_set_in(definition.flags) && usize::from(definition.bone_or_part) == index
          })
          .count(),
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use xrf_skeleton::{
    SkeletonMotion, SkeletonMotionBank, SkeletonMotionDefinition, SkeletonMotionPayload, SkeletonPart, SkeletonPartBone,
  };

  use super::ArchiveOmfPart;

  fn skeleton_motion(flags: u32, bone_or_part: u16) -> SkeletonMotion {
    SkeletonMotion {
      definition: SkeletonMotionDefinition {
        name: String::from("motion"),
        flags,
        bone_or_part,
        motion: 0,
        speed: 1.0,
        power: 1.0,
        accrue: 2.0,
        falloff: 2.0,
        marks: Vec::new(),
      },
      payload: SkeletonMotionPayload {
        label: String::from("motion"),
        count: 1,
        keys: Vec::new(),
      },
    }
  }

  #[test]
  fn a_part_counts_the_cycles_that_name_it_and_not_the_effects() {
    let bank: SkeletonMotionBank = SkeletonMotionBank {
      version: SkeletonMotionBank::MAXIMUM_VERSION,
      parts: vec![
        SkeletonPart {
          name: String::from("torso"),
          bones: vec![SkeletonPartBone {
            name: String::from("bip01_spine"),
            run: 0,
          }],
        },
        SkeletonPart {
          name: String::from("legs"),
          bones: Vec::new(),
        },
      ],
      motions: vec![
        skeleton_motion(0, 0),
        skeleton_motion(0, 0),
        skeleton_motion(0, 1),
        // An effect on bone 0, which is not a cycle on part 0.
        skeleton_motion(1, 0),
        // The index that names nothing.
        skeleton_motion(0, u16::MAX),
      ],
    };

    let described: Vec<ArchiveOmfPart> = ArchiveOmfPart::of_all(&bank);

    assert_eq!(described[0].name, "torso");
    assert_eq!(described[0].bones, vec![String::from("bip01_spine")]);
    assert_eq!(described[0].cycles, 2);
    assert_eq!(described[1].cycles, 1);
  }
}
