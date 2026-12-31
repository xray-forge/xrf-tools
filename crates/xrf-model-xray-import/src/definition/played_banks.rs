use xray_ogf::{OgfKinematicsChunk, OgfSkeleton};
use xray_skeleton::SkeletonPart;
use xrf_vfs::{XrayLogicalPath, XraySearch};
use xrf_visual::VisualDependencies;

use crate::definition::bank_parts::BankParts;
use crate::definition::definition_name::DefinitionName;
use crate::definition::partition_file::PartitionFile;

/// Motion banks that a model plays.
#[derive(Debug, Default)]
pub(crate) struct PlayedBanks {
  /// Names of their clip sets, the one whose clips win first. X-Ray looks through its banks from the last.
  pub(crate) clip_sets: Vec<String>,
  /// Partitions of the first bank that has several.
  pub(crate) parts: Vec<SkeletonPart>,
  /// References of the banks that were not found or do not read, in lower case.
  pub(crate) missing: Vec<String>,
}

impl PlayedBanks {
  /// End of a reference to every bank of a directory.
  const WHOLE_DIRECTORY: [&'static str; 2] = ["\\*.omf", "\\*"];

  /// Finds the banks that the `references` of X-Ray's model at `model` name.
  pub(crate) fn find(
    references: Option<OgfKinematicsChunk>,
    model: &XrayLogicalPath,
    search: &XraySearch,
    banks: &BankParts,
  ) -> Self {
    let skeleton: OgfSkeleton = OgfSkeleton {
      kinematics: references,
      ..OgfSkeleton::default()
    };
    let mut played: Self = Self::default();

    for dependency in VisualDependencies::resolve_motions(&skeleton, search).motions {
      let reference: String = dependency.reference.to_lowercase();
      let found = dependency.resolution.get_assets();
      let directory: Option<&str> = Self::WHOLE_DIRECTORY.iter().find_map(|it| reference.strip_suffix(it));
      let mut is_missing: bool = found.is_empty();

      match directory {
        // One name stands for all that is below it.
        Some(directory) => played.push(DefinitionName::of_reference(directory)),
        None if is_missing => played.push(DefinitionName::of_reference(&reference)),
        None => found
          .iter()
          .for_each(|it| played.push(DefinitionName::of_file(it.get_logical_path()))),
      }

      for bank in found {
        match banks.read(search, bank) {
          Some(parts) if played.parts.is_empty() && parts.len() > 1 => played.parts.clone_from(&parts),
          Some(_) => {}
          None => is_missing = true,
        }
      }

      if is_missing {
        played.missing.push(reference);
      }
    }

    if played.parts.len() > 1 {
      PartitionFile::replace_bones(&mut played.parts, model, search);
    }

    played
  }

  /// Puts a clip set before the earlier ones, also when it is one of them.
  fn push(&mut self, clip_set: String) {
    self.clip_sets.retain(|it| *it != clip_set);
    self.clip_sets.insert(0, clip_set);
  }
}
