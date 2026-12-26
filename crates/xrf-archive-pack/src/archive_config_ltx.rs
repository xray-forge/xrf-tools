use xrf_error::XrfResult;
use xrf_ltx::{Ltx, LtxSectionWrite};

use crate::pack::config::{ArchivePackHeader, ArchivePackHeaderEntry};

/// Reads and writes the LTX sections that packing and patching configurations share: `[options] exclude_exts`,
/// `[header]`, and sections listing bare names.
pub(crate) struct ArchiveConfigLtx;

impl ArchiveConfigLtx {
  /// Section holding the extension patterns that keep a file out, named as in xrCompress.
  pub(crate) const SECTION_OPTIONS: &str = "options";

  /// Key of `[options]` listing those patterns, comma-separated.
  pub(crate) const KEY_EXCLUDE_EXTENSIONS: &str = "exclude_exts";

  /// Section whose pairs become the archive's header.
  pub(crate) const SECTION_HEADER: &str = "header";

  /// Returns the patterns of `[options] exclude_exts`, or `None` when the file has no such key.
  pub(crate) fn read_extensions(ltx: &Ltx) -> Option<Vec<String>> {
    let extensions: &str = ltx.section(Self::SECTION_OPTIONS)?.get(Self::KEY_EXCLUDE_EXTENSIONS)?;

    Some(
      extensions
        .split(',')
        .map(str::trim)
        .filter(|pattern| !pattern.is_empty())
        .map(String::from)
        .collect(),
    )
  }

  /// Returns the keys of a section as bare names, or `None` when the file has no such section.
  pub(crate) fn read_names(ltx: &Ltx, section_name: &str) -> Option<Vec<String>> {
    let section = ltx.section(section_name)?;

    Some(section.iter().map(|(name, _)| String::from(name)).collect())
  }

  /// Returns the header made of the `[header]` pairs in file order, or `None` when the file has no such section.
  pub(crate) fn read_header(ltx: &Ltx) -> Option<ArchivePackHeader> {
    let section = ltx.section(Self::SECTION_HEADER)?;

    Some(ArchivePackHeader::new(
      section
        .iter()
        .map(|(key, value)| ArchivePackHeaderEntry::new(key, value))
        .collect(),
    ))
  }

  /// Writes `[options] exclude_exts`, or nothing when there are no patterns.
  pub(crate) fn write_extensions(ltx: &mut Ltx, extensions: &[String]) {
    if !extensions.is_empty() {
      Self::set(
        ltx,
        Self::SECTION_OPTIONS,
        Self::KEY_EXCLUDE_EXTENSIONS,
        &extensions.join(","),
      );
    }
  }

  /// Writes names as the keys of a section, without values, as xrCompress reads `[include_files]`.
  pub(crate) fn write_names(ltx: &mut Ltx, section_name: &str, names: &[String]) {
    for name in names {
      Self::set(ltx, section_name, name, "");
    }
  }

  /// Writes the header as the `[header]` section.
  pub(crate) fn write_header(ltx: &mut Ltx, header: Option<&ArchivePackHeader>) {
    for entry in header.map(ArchivePackHeader::entries).unwrap_or_default() {
      Self::set(ltx, Self::SECTION_HEADER, &entry.key, &entry.value);
    }
  }

  /// Sets one key in a section, creating the section when it is missing.
  pub(crate) fn set(ltx: &mut Ltx, section_name: &str, key: &str, value: &str) {
    ltx.with_section(section_name).set(key, value);
  }

  /// Returns the bytes of a configuration file, in the Windows-1251 the reader decodes.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when a rule cannot be encoded in Windows-1251.
  pub(crate) fn render(ltx: &Ltx) -> XrfResult<Vec<u8>> {
    let mut rendered: Vec<u8> = Vec::new();

    ltx.write_to(&mut rendered)?;

    Ok(rendered)
  }
}
