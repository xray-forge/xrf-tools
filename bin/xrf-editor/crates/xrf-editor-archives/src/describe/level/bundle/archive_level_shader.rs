use serde::Serialize;
use xray_shaders::ShaderLibraryFile;

use crate::describe::description::ArchiveReferenceStatus;

/// Blender a surface draws with, and whether the browsed subject defines it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelShader {
  pub name: String,
  pub status: ArchiveReferenceStatus,
}

impl ArchiveLevelShader {
  /// Looks up one shader name in the library, or leaves its status unknown without one.
  pub fn of(name: &str, library: Option<&ShaderLibraryFile>) -> Self {
    Self {
      name: name.to_owned(),
      status: match library {
        None => ArchiveReferenceStatus::Unknown,
        Some(library) if library.contains_blender(name) => ArchiveReferenceStatus::Present,
        Some(_) => ArchiveReferenceStatus::Absent,
      },
    }
  }
}

#[cfg(test)]
mod tests {
  use xray_shaders::ShaderLibraryFile;

  use super::ArchiveLevelShader;
  use crate::describe::description::ArchiveReferenceStatus;

  #[test]
  fn a_name_no_library_can_be_asked_about_is_unknown_rather_than_absent() {
    // Without a library to search, a shader is unknown rather than missing.
    assert_eq!(
      ArchiveLevelShader::of("default", None).status,
      ArchiveReferenceStatus::Unknown
    );
  }

  #[test]
  fn a_name_an_open_library_does_not_define_is_absent() {
    assert_eq!(
      ArchiveLevelShader::of("default", Some(&ShaderLibraryFile::default())).status,
      ArchiveReferenceStatus::Absent
    );
  }
}
