use std::path::Path;

use crate::file_extension::{get_file_extension, get_path_extension};
use crate::xray_extension::XrayExtension;

/// Extension of a file name: a known one, an unknown one, or none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XrayExtensionOf<'a> {
  Known(XrayExtension),
  /// Extension that [`XrayExtension`] does not declare, as authored.
  Unknown(&'a str),
  /// No extension, as in a level's own `level` file.
  None,
}

impl<'a> XrayExtensionOf<'a> {
  /// Reads the extension of `name`, an engine path or a host file name.
  pub fn of(name: &'a str) -> Self {
    Self::of_split(get_file_extension(name))
  }

  /// Reads the extension of a host path, from its file name alone.
  pub fn of_path(path: &'a Path) -> Self {
    Self::of_split(get_path_extension(path))
  }

  /// Classifies an extension split off a name.
  fn of_split(extension: Option<&'a str>) -> Self {
    match extension {
      Some(extension) => match XrayExtension::parse(extension) {
        Some(known) => Self::Known(known),
        None => Self::Unknown(extension),
      },
      None => Self::None,
    }
  }

  /// Returns the known extension, or `None` for an unknown or absent one.
  pub fn known(self) -> Option<XrayExtension> {
    match self {
      Self::Known(extension) => Some(extension),
      Self::Unknown(_) | Self::None => None,
    }
  }

  /// Returns the extension as text: the declared spelling of a known one, the authored text of an unknown one.
  pub fn as_str(self) -> Option<&'a str> {
    match self {
      Self::Known(extension) => Some(extension.as_str()),
      Self::Unknown(extension) => Some(extension),
      Self::None => None,
    }
  }
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};

  use xrf_testing::HostFilesystem;

  use super::{XrayExtension, XrayExtensionOf};

  #[test]
  fn reads_a_modelled_extension_off_a_name() {
    assert_eq!(
      XrayExtensionOf::of("configs\\system.ltx"),
      XrayExtensionOf::Known(XrayExtension::Ltx)
    );
    assert_eq!(
      XrayExtensionOf::of("meshes/actors/stalker.ogf"),
      XrayExtensionOf::Known(XrayExtension::Ogf)
    );
    assert_eq!(
      XrayExtensionOf::of("shaders\\r1\\.s"),
      XrayExtensionOf::Known(XrayExtension::S)
    );
  }

  #[test]
  fn reads_a_modelled_extension_whatever_case_the_name_was_authored_in() {
    assert_eq!(
      XrayExtensionOf::of("TEXTURES\\WPN\\AK74.DDS"),
      XrayExtensionOf::Known(XrayExtension::Dds)
    );
  }

  #[test]
  fn keeps_the_text_of_a_spelling_it_does_not_model() {
    assert_eq!(
      XrayExtensionOf::of("textures\\wpn\\ak74.psd"),
      XrayExtensionOf::Unknown("psd")
    );
    assert_eq!(
      XrayExtensionOf::of("textures\\wpn\\ak74.PSD"),
      XrayExtensionOf::Unknown("PSD")
    );
  }

  #[test]
  fn tells_an_unknown_extension_apart_from_no_extension() {
    assert_eq!(XrayExtensionOf::of("readme.docx"), XrayExtensionOf::Unknown("docx"));
    assert_eq!(XrayExtensionOf::of("levels\\l01_escape\\level"), XrayExtensionOf::None);
    assert_eq!(
      XrayExtensionOf::of("configs\\weapons.old\\readme"),
      XrayExtensionOf::None
    );
    assert_eq!(XrayExtensionOf::of(""), XrayExtensionOf::None);
  }

  #[test]
  fn reads_a_path_extension_off_the_file_name_alone() {
    assert_eq!(
      XrayExtensionOf::of_path(Path::new("configs/system.ltx")),
      XrayExtensionOf::Known(XrayExtension::Ltx)
    );
    assert_eq!(
      XrayExtensionOf::of_path(Path::new("preview.PSD")),
      XrayExtensionOf::Unknown("PSD")
    );
    // The dot belongs to the directory, so the file has no extension.
    assert_eq!(
      XrayExtensionOf::of_path(Path::new("out.json/pack")),
      XrayExtensionOf::None
    );
  }

  #[test]
  fn reads_a_path_extension_through_a_parent_directory_that_is_not_valid_text() {
    // Converting the whole path with `to_str` fails here, though the file name is valid text.
    let path: PathBuf = PathBuf::from(HostFilesystem::non_unicode_file_name()).join("pack.ltx");

    assert!(path.to_str().is_none(), "the whole path has to be unreadable as text");
    assert_eq!(
      XrayExtensionOf::of_path(&path),
      XrayExtensionOf::Known(XrayExtension::Ltx)
    );
  }

  #[test]
  fn answers_the_variant_only_for_a_modelled_spelling() {
    assert_eq!(
      XrayExtensionOf::of("configs\\system.ltx").known(),
      Some(XrayExtension::Ltx)
    );
    assert_eq!(XrayExtensionOf::of("preview.psd").known(), None);
    assert_eq!(XrayExtensionOf::of("level").known(), None);
  }

  #[test]
  fn names_the_extension_of_both_kinds_of_answer() {
    assert_eq!(XrayExtensionOf::of("textures\\a.DDS").as_str(), Some("dds"));
    assert_eq!(XrayExtensionOf::of("preview.psd").as_str(), Some("psd"));
    assert_eq!(XrayExtensionOf::of("level").as_str(), None);
  }
}
