use serde::Serialize;
use xray_skeleton::SkeletonPart;

/// Index of a definition that names no target, `BI_NONE` (`xrCore/Animation/Bone.hpp`).
const UNNAMED_INDEX: u16 = u16::MAX;

/// Target a motion plays on.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ArchiveOmfTarget {
  // Cycle played on one part. The name is absent when the partition has no such part.
  Part { index: u16, name: Option<String> },
  // Effect played on one bone. The name is absent when no part drives the bone, because only parts store bone names.
  Bone { index: u16, name: Option<String> },
  // `BI_NONE`: neither a part nor a bone, as in 70% of vanilla's cycles.
  Unnamed,
}

impl ArchiveOmfTarget {
  /// Resolves a definition's `bone_or_part` in the partition of its bank.
  pub fn of(index: u16, is_fx: bool, parts: &[SkeletonPart]) -> Self {
    if index == UNNAMED_INDEX {
      return Self::Unnamed;
    }

    if is_fx {
      Self::Bone {
        index,
        name: Self::find_bone(index, parts),
      }
    } else {
      Self::Part {
        index,
        name: parts.get(usize::from(index)).map(|part| part.name.clone()),
      }
    }
  }

  /// Finds the name of a bone by its global index, in all parts, because only the partition stores bone names.
  fn find_bone(index: u16, parts: &[SkeletonPart]) -> Option<String> {
    parts
      .iter()
      .flat_map(|part| &part.bones)
      .find(|bone| bone.run == u32::from(index))
      .map(|bone| bone.name.clone())
  }
}

#[cfg(test)]
mod tests {
  use xray_skeleton::{SkeletonPart, SkeletonPartBone};

  use super::ArchiveOmfTarget;

  fn partition() -> Vec<SkeletonPart> {
    vec![
      SkeletonPart {
        name: String::from("torso"),
        bones: vec![
          SkeletonPartBone {
            name: String::from("bip01_spine"),
            run: 0,
          },
          SkeletonPartBone {
            name: String::from("bip01_head"),
            run: 1,
          },
        ],
      },
      SkeletonPart {
        name: String::from("legs"),
        bones: vec![SkeletonPartBone {
          name: String::from("bip01_l_thigh"),
          run: 2,
        }],
      },
    ]
  }

  #[test]
  fn a_cycle_names_the_part_it_plays_on() {
    assert_eq!(
      ArchiveOmfTarget::of(1, false, &partition()),
      ArchiveOmfTarget::Part {
        index: 1,
        name: Some(String::from("legs"))
      }
    );
  }

  #[test]
  fn an_effect_names_the_bone_it_plays_on() {
    assert_eq!(
      ArchiveOmfTarget::of(2, true, &partition()),
      ArchiveOmfTarget::Bone {
        index: 2,
        name: Some(String::from("bip01_l_thigh"))
      }
    );
  }

  #[test]
  fn an_index_the_partition_does_not_declare_keeps_its_number() {
    assert_eq!(
      ArchiveOmfTarget::of(7, false, &partition()),
      ArchiveOmfTarget::Part { index: 7, name: None }
    );
    assert_eq!(
      ArchiveOmfTarget::of(7, true, &partition()),
      ArchiveOmfTarget::Bone { index: 7, name: None }
    );
  }

  #[test]
  fn the_index_that_names_nothing_is_read_as_naming_nothing() {
    assert_eq!(
      ArchiveOmfTarget::of(u16::MAX, false, &partition()),
      ArchiveOmfTarget::Unnamed
    );
    assert_eq!(
      ArchiveOmfTarget::of(u16::MAX, true, &partition()),
      ArchiveOmfTarget::Unnamed
    );
  }
}
