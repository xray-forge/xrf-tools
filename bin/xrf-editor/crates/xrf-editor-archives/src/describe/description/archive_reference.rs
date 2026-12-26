use serde::Serialize;
use xrf_vfs::{XrayAssetType, XrayLogicalPath};

use crate::describe::description::ArchiveReferenceStatus;
use crate::describe::source::ArchiveDescribeSource;

/// One file that a description names, with its lookup result.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveReference {
  /// Name as authored, in engine style and without the extension the loader adds.
  pub name: String,
  /// Engine path the name was looked up as, or `None` when the name cannot form a logical path.
  pub path: Option<String>,
  /// Name under which the open subject lists the file, used to select it in the tree.
  pub entry: Option<String>,
  pub status: ArchiveReferenceStatus,
}

impl ArchiveReference {
  /// Looks up a reference in the browsed subject, by the engine's path rules for `asset_type`.
  pub fn resolve(source: &ArchiveDescribeSource<'_>, asset_type: XrayAssetType, name: &str) -> Self {
    match Self::find_engine_path(asset_type, name) {
      Some(path) => Self::of_engine_path(source, name.to_owned(), path),
      None => Self::unresolvable(name),
    }
  }

  /// Looks up a file by a known engine path rather than by an authored name.
  pub fn of_path(source: &ArchiveDescribeSource<'_>, path: &str) -> Self {
    Self::of_engine_path(source, path.to_owned(), path.to_owned())
  }

  /// Creates a reference whose name cannot form a path, so nothing was looked up.
  pub fn unresolvable(name: &str) -> Self {
    Self {
      name: name.to_owned(),
      path: None,
      entry: None,
      status: ArchiveReferenceStatus::Unknown,
    }
  }

  fn of_engine_path(source: &ArchiveDescribeSource<'_>, name: String, path: String) -> Self {
    let entry: Option<String> = source.find_entry(&path);

    Self {
      name,
      status: if entry.is_some() {
        ArchiveReferenceStatus::Present
      } else {
        ArchiveReferenceStatus::Absent
      },
      path: Some(path),
      entry,
    }
  }

  /// Returns the engine path of a reference of `asset_type`, or `None` when the name cannot form one.
  fn find_engine_path(asset_type: XrayAssetType, reference: &str) -> Option<String> {
    let path: XrayLogicalPath = asset_type.get_rules()?.locate(reference).ok()?;

    Some(path.as_str().to_owned())
  }
}

#[cfg(test)]
mod tests {
  use xrf_vfs::XrayAssetType;

  use super::ArchiveReference;

  #[test]
  fn a_texture_reference_takes_its_directory_and_extension_from_the_kind() {
    assert_eq!(
      ArchiveReference::find_engine_path(XrayAssetType::Dds, "act\\act_arm_1_bump").as_deref(),
      Some("textures\\act\\act_arm_1_bump.dds")
    );
  }

  #[test]
  fn a_reference_is_normalized_to_the_identity_the_engine_registers() {
    assert_eq!(
      ArchiveReference::find_engine_path(XrayAssetType::Dds, "ACT/Act_Arm_1").as_deref(),
      Some("textures\\act\\act_arm_1.dds")
    );
  }

  #[test]
  fn a_name_that_is_not_a_path_makes_no_lookup() {
    // Folding these hand-written names into a path would report a broken reference as one that resolves.
    for name in ["act\\..\\..\\secret", "act\\\\arm", ".\\act\\arm"] {
      assert_eq!(
        ArchiveReference::find_engine_path(XrayAssetType::Dds, name),
        None,
        "'{name}' is not a path"
      );
    }
  }
}
