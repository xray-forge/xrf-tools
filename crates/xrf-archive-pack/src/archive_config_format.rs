use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_extension::{XrayExtension, XrayExtensionOf};
use xrf_fs::format_path;

/// File format of a packing or patching configuration.
///
/// Both formats carry the same fields: LTX is the xrCompress dialect, and JSON is easier for automation to write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArchiveConfigFormat {
  /// LTX with `[include_folders]` for packing, `[include]` and `[ignore]` for patching, and a `[header]` in both.
  Ltx,
  /// JSON form of [`crate::ArchivePackConfigJson`] and [`crate::ArchivePatchConfigJson`].
  Json,
}

impl ArchiveConfigFormat {
  /// Returns the format of a packing configuration from its path's extension.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming both formats when the extension is missing or unsupported.
  pub fn of_pack_config<P: AsRef<Path>>(path: P) -> XrfResult<Self> {
    Self::of_config(path.as_ref(), "packing")
  }

  /// Returns the format of a patching configuration from its path's extension.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming both formats when the extension is missing or unsupported.
  pub fn of_patch_config<P: AsRef<Path>>(path: P) -> XrfResult<Self> {
    Self::of_config(path.as_ref(), "patching")
  }

  /// Returns the format of a path, with `subject` naming the kind of configuration in a refusal.
  ///
  /// The contents are never inspected: `pack.txt` holding LTX is reported as a naming mistake.
  fn of_config(path: &Path, subject: &str) -> XrfResult<Self> {
    match XrayExtensionOf::of_path(path) {
      XrayExtensionOf::Known(XrayExtension::Ltx) => Ok(Self::Ltx),
      XrayExtensionOf::Known(XrayExtension::Json) => Ok(Self::Json),
      XrayExtensionOf::None => Err(XrfError::invalid(format!(
        "Cannot read '{}' as a {subject} configuration: it has no extension, and the format is taken from one. Name \
         it '.{}' or '.{}'.",
        format_path(path),
        XrayExtension::Ltx,
        XrayExtension::Json
      ))),
      other => Err(XrfError::invalid(format!(
        "Cannot read '{}' as a {subject} configuration: '.{}' is not a supported format. Name it '.{}' or '.{}'.",
        format_path(path),
        other.as_str().unwrap_or_default().to_ascii_lowercase(),
        XrayExtension::Ltx,
        XrayExtension::Json
      ))),
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfError;

  use super::ArchiveConfigFormat;

  #[test]
  fn selects_a_codec_from_the_extension_without_case() {
    for name in ["pack.ltx", "pack.LTX", "nested\\dir\\pack.Ltx"] {
      assert_eq!(
        ArchiveConfigFormat::of_pack_config(name).expect("ltx is recognized"),
        ArchiveConfigFormat::Ltx
      );
    }

    for name in ["patch.json", "patch.JSON"] {
      assert_eq!(
        ArchiveConfigFormat::of_patch_config(name).expect("json is recognized"),
        ArchiveConfigFormat::Json
      );
    }
  }

  #[test]
  fn each_configuration_is_refused_by_its_own_noun() {
    let packing: XrfError = ArchiveConfigFormat::of_pack_config("pack.txt").expect_err("txt is not a format");
    let patching: XrfError = ArchiveConfigFormat::of_patch_config("patch.txt").expect_err("txt is not a format");

    assert!(packing.to_string().contains("as a packing configuration"), "{packing}");
    assert!(
      patching.to_string().contains("as a patching configuration"),
      "{patching}"
    );
  }

  #[test]
  fn names_both_supported_formats_whichever_way_selection_failed() {
    let unsupported: XrfError = ArchiveConfigFormat::of_pack_config("pack.txt").expect_err("txt is not a format");
    let missing: XrfError = ArchiveConfigFormat::of_pack_config("pack").expect_err("an extension is required");

    assert!(unsupported.to_string().contains("'.txt' is not a supported format"));

    for error in [&unsupported, &missing] {
      assert!(error.to_string().contains("'.ltx'"), "{error}");
      assert!(error.to_string().contains("'.json'"), "{error}");
    }
  }

  #[test]
  fn names_a_refused_extension_in_one_case_whether_or_not_the_vocabulary_models_it() {
    // `XrayExtensionOf::as_str` lower-cases only the extensions it models, so the message must not mix the two cases.
    let modelled: XrfError = ArchiveConfigFormat::of_pack_config("pack.XML").expect_err("xml is not a format");
    let unmodelled: XrfError = ArchiveConfigFormat::of_pack_config("pack.TXT").expect_err("txt is not a format");

    assert!(
      modelled.to_string().contains("'.xml' is not a supported format"),
      "{modelled}"
    );
    assert!(
      unmodelled.to_string().contains("'.txt' is not a supported format"),
      "{unmodelled}"
    );
  }

  #[test]
  fn a_dot_in_a_directory_name_is_not_the_format_of_the_file_inside_it() {
    // The dot belongs to a directory name, not to the file.
    let error: XrfError = ArchiveConfigFormat::of_pack_config("out.json\\pack").expect_err("the file has no extension");

    assert!(error.to_string().contains("it has no extension"), "{error}");
  }
}
