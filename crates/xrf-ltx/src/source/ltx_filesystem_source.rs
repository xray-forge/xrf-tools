use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{MAIN_SEPARATOR_STR, Path, PathBuf};
use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::format_path;

use crate::document::LtxDocument;
use crate::ltx::Ltx;
use crate::source::{LtxDocumentSource, LtxIncludeMask};

/// Document source over the host filesystem.
#[derive(Default)]
pub(crate) struct LtxFilesystemSource;

impl LtxDocumentSource for LtxFilesystemSource {
  fn read_document(&self, logical_path: &str) -> XrfResult<Option<Arc<LtxDocument>>> {
    let path: PathBuf = PathBuf::from(logical_path);

    match xrf_fs::File::open(&path) {
      Ok(mut file) => Ok(Some(Arc::new(Ltx::read_document_from(&mut file)?))),
      // A config generated from TypeScript is absent until the project is built, and an unbuilt project must still
      // parse.
      Err(error) if error.kind() == io::ErrorKind::NotFound && Self::is_raw_ts_variant_existing(&path) => Ok(None),
      Err(error) => Err(XrfError::io(
        format!("Failed to read included ltx file '{}': {error}", format_path(&path)),
        error.kind(),
      )),
    }
  }

  fn is_accounted_for(&self, logical_path: &str) -> XrfResult<bool> {
    let path: &Path = Path::new(logical_path);

    Ok(path.is_file() || Self::is_raw_ts_variant_existing(path))
  }

  /// Refuses a match whose name is not valid Unicode, since a lossy name would silently read a different file or none.
  fn resolve_include(&self, directory: &str, statement: &str) -> XrfResult<Vec<String>> {
    Self::resolve_include_paths(Path::new(directory), statement)?
      .into_iter()
      .map(|path| {
        path.into_os_string().into_string().map_err(|path| {
          XrfError::invalid(format!(
            "Failed to include ltx file '{}', its name is not valid Unicode",
            format_path(Path::new(&path))
          ))
        })
      })
      .collect()
  }

  fn list_file_names(&self, directory: &str) -> XrfResult<Vec<String>> {
    let entries = match xrf_fs::read_dir(directory) {
      Ok(entries) => entries,
      Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
      Err(error) => return Err(error.into()),
    };

    let mut names: Vec<String> = entries
      .flatten()
      .filter(|entry| entry.path().is_file())
      .map(|entry| entry.file_name().to_string_lossy().into_owned())
      .collect();

    names.sort();

    Ok(names)
  }
}

impl LtxFilesystemSource {
  /// Returns the files an include statement names in `directory`, sorted so section merging is deterministic.
  ///
  /// The statement's `\` separators become the host's. A mask such as `w_*.ltx` matches files directly in its own
  /// directory, including names that are not valid Unicode (see [`LtxIncludeMask::matches`]).
  fn resolve_include_paths(directory: &Path, statement: &str) -> XrfResult<Vec<PathBuf>> {
    let included_path: PathBuf = directory.join(statement.replace('\\', MAIN_SEPARATOR_STR));

    if !LtxIncludeMask::is_mask(statement) {
      return Ok(vec![included_path]);
    }

    let (Some(parent), Some(mask)) = (
      included_path.parent(),
      included_path.file_name().map(OsStr::as_encoded_bytes),
    ) else {
      return Err(XrfError::invalid(format!(
        "Failed to resolve the directory of wildcard include {statement}"
      )));
    };

    let entries: xrf_fs::ReadDir = match xrf_fs::read_dir(parent) {
      Ok(entries) => entries,
      Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
      Err(error) => return Err(error.into()),
    };
    let mut resolved: Vec<PathBuf> = Vec::new();

    for entry in entries {
      let entry: xrf_fs::DirEntry = entry?;
      let file_name: OsString = entry.file_name();

      if LtxIncludeMask::matches(file_name.as_encoded_bytes(), mask) && entry.path().is_file() {
        resolved.push(entry.path());
      }
    }

    resolved.sort();

    Ok(resolved)
  }

  /// Returns whether an absent `.ltx` has a `.ts` counterpart, meaning the config is generated and not built yet.
  fn is_raw_ts_variant_existing(path: &Path) -> bool {
    XrayExtension::Ltx.matches_path(path) && path.with_extension(XrayExtension::Ts.as_str()).exists()
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use xrf_error::XrfResult;
  use xrf_testing::GeneratedResources;

  use crate::ltx::Ltx;

  #[test]
  fn loads_each_file_matched_by_wildcard_include() -> XrfResult {
    // A section file left by an earlier run would match this run's wildcard.
    let root: PathBuf = GeneratedResources::create_dir("include/wildcard")?;
    let sections: PathBuf = root.join("sections");
    let root_ltx: PathBuf = root.join("root.ltx");

    xrf_fs::create_dir_all(&sections)?;
    xrf_fs::write(&root_ltx, "#include \"sections\\section_*.ltx\"\n")?;
    xrf_fs::write(sections.join("section_first.ltx"), "[first]\n")?;
    xrf_fs::write(sections.join("section_second.ltx"), "[second]\n")?;
    xrf_fs::write(sections.join("ignored.ltx"), "[ignored]\n")?;

    let ltx: Ltx = Ltx::read_from_file_standard(&root_ltx)?;

    assert!(ltx.has_section("first"));
    assert!(ltx.has_section("second"));
    assert!(!ltx.has_section("ignored"));

    xrf_fs::remove_dir_all(root)?;

    Ok(())
  }

  #[test]
  #[cfg(target_os = "linux")]
  fn refuses_a_wildcard_match_whose_file_name_is_not_valid_unicode() -> XrfResult {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let root: PathBuf = GeneratedResources::create_dir("include/wildcard_non_utf8")?;
    let sections: PathBuf = root.join("sections");
    let root_ltx: PathBuf = root.join("root.ltx");
    let non_unicode_name: &OsStr = OsStr::from_bytes(b"section_\xffbroken.ltx");

    assert!(non_unicode_name.to_str().is_none());

    xrf_fs::create_dir_all(&sections)?;
    xrf_fs::write(&root_ltx, "#include \"sections\\section_*.ltx\"\n")?;
    xrf_fs::write(sections.join("section_readable.ltx"), "[readable]\n")?;
    xrf_fs::write(sections.join(non_unicode_name), "[non_unicode]\n")?;

    let error: String = Ltx::read_from_file_standard(&root_ltx)
      .expect_err("a match whose name is not valid Unicode to be refused")
      .to_string();

    assert!(error.contains("not valid Unicode"), "{error}");
    assert!(error.contains("section_"), "{error}");

    // Removed, since the CI cache archives `target/` with tar, which cannot read a name that is not valid Unicode.
    xrf_fs::remove_dir_all(root)?;

    Ok(())
  }
}
