use xray_ogf::{OgfKinematicsChunk, OgfSkeleton};
use xray_skeleton::SkeletonPart;
use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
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
  /// References of the banks that were not found, in lower case.
  pub(crate) missing: Vec<String>,
  /// Banks, and the file of the model's partitions, that were found and do not read, and why.
  pub(crate) unread: BTreeMap<XrayLogicalPath, String>,
}

impl PlayedBanks {
  /// End of a reference to every bank of a directory.
  const WHOLE_DIRECTORY: [&'static str; 2] = ["\\*.omf", "\\*"];

  /// Finds the banks that the `references` of X-Ray's model at `model` name.
  ///
  /// # Errors
  ///
  /// Returns an error when the file of its partitions has no path in a tree.
  pub(crate) fn find(
    references: Option<OgfKinematicsChunk>,
    model: &XrayLogicalPath,
    search: &XraySearch,
    banks: &BankParts,
  ) -> XrfResult<Self> {
    let skeleton: OgfSkeleton = OgfSkeleton {
      kinematics: references,
      ..OgfSkeleton::default()
    };
    let mut played: Self = Self::default();

    for dependency in VisualDependencies::resolve_motions(&skeleton, search).motions {
      let reference: String = dependency.reference.to_lowercase();
      let found = dependency.resolution.get_assets();

      if found.is_empty() {
        // The name of a directory stands for all that is below it.
        played.push(DefinitionName::of_reference(
          Self::WHOLE_DIRECTORY
            .iter()
            .find_map(|it| reference.strip_suffix(it))
            .unwrap_or(&reference),
        ));
        played.missing.push(reference);
      }

      // Each is named, since the clip sets of a directory's name would win in the order of their names.
      for bank in found {
        played.push(DefinitionName::of_file(bank.get_logical_path()));

        match banks.read(search, bank) {
          Ok(parts) if played.parts.is_empty() && parts.len() > 1 => played.parts.clone_from(&parts),
          Ok(_) => {}
          Err(reason) => {
            played.unread.insert(bank.get_logical_path().clone(), reason);
          }
        }
      }
    }

    if played.parts.len() > 1
      && let Some(file) = PartitionFile::find(model, search)?
      && let Err(error) = PartitionFile::replace_bones(&mut played.parts, &file, search)
    {
      played.unread.insert(file.get_logical_path().clone(), error.to_string());
    }

    Ok(played)
  }

  /// Puts a clip set before the earlier ones, also when it is one of them.
  fn push(&mut self, clip_set: String) {
    self.clip_sets.retain(|it| *it != clip_set);
    self.clip_sets.insert(0, clip_set);
  }
}
