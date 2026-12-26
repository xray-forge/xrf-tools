use std::fmt::{Display, Formatter, Result as FormatResult};
use std::path::Path;

use serde::Serialize;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::get_path_extension;
use xrf_fs::format_path;

/// Layout of a volume file, taken from its extension.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ArchiveVolumeFormat {
  /// Chunked volume of the engine, `.db*` and `.xdb*`.
  Db,
  /// Volume of LZ4 blocks, `.xrfdb*`, read only by these tools and the native game.
  Xrfdb,
}

impl ArchiveVolumeFormat {
  /// Returns the format of a path's extension, ignoring case, or `None` when it names no volume.
  pub fn of_path(path: impl AsRef<Path>) -> Option<Self> {
    Self::of_extension(&get_path_extension(path.as_ref())?.to_ascii_lowercase())
  }

  /// Returns the format of a lowercase extension without its dot, or `None` when it names no volume.
  ///
  /// Only the start is compared, because the engine opens any extension starting with `db` or `xdb` as an archive.
  pub fn of_extension(extension: &str) -> Option<Self> {
    if extension.starts_with("xrfdb") {
      Some(Self::Xrfdb)
    } else if extension.starts_with("db") || extension.starts_with("xdb") {
      Some(Self::Db)
    } else {
      None
    }
  }

  /// Checks that a set does not mix both formats, which have no order between them. Paths that name no volume are
  /// ignored.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming the first volume of each format.
  pub fn ensure_single<'a>(volumes: impl IntoIterator<Item = &'a Path>) -> XrfResult {
    let mut db: Option<&Path> = None;
    let mut xrfdb: Option<&Path> = None;

    for volume in volumes {
      match Self::of_path(volume) {
        Some(Self::Db) => db = db.or(Some(volume)),
        Some(Self::Xrfdb) => xrfdb = xrfdb.or(Some(volume)),
        None => {}
      }

      if let (Some(db), Some(xrfdb)) = (db, xrfdb) {
        return Err(XrfError::invalid(format!(
          "archives of two formats cannot be read as one set: {} and {}",
          format_path(db),
          format_path(xrfdb)
        )));
      }
    }

    Ok(())
  }
}

impl Display for ArchiveVolumeFormat {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
    formatter.write_str(match self {
      Self::Db => "db",
      Self::Xrfdb => "xrfdb",
    })
  }
}

#[cfg(test)]
mod tests {
  use std::path::Path;

  use super::ArchiveVolumeFormat;

  #[test]
  fn an_extension_names_the_format_without_case() {
    for path in ["game.db", "GAME.DB0", "mod.xdb1", ".xdb1"] {
      assert_eq!(
        ArchiveVolumeFormat::of_path(path),
        Some(ArchiveVolumeFormat::Db),
        "{path}"
      );
    }

    for path in ["game.xrfdb", "GAME.XRFDB0", "textures.xrfdb12"] {
      assert_eq!(
        ArchiveVolumeFormat::of_path(path),
        Some(ArchiveVolumeFormat::Xrfdb),
        "{path}"
      );
    }

    assert_eq!(ArchiveVolumeFormat::of_path("readme.xrf"), None);
  }

  #[test]
  fn a_set_of_both_formats_is_refused_naming_one_of_each() {
    let error: String = ArchiveVolumeFormat::ensure_single(["a.db0", "b.db1", "c.xrfdb0", "d.xrfdb1"].map(Path::new))
      .unwrap_err()
      .to_string();

    assert!(error.contains("a.db0") && error.contains("c.xrfdb0"), "got: {error}");
    assert!(ArchiveVolumeFormat::ensure_single(["a.db0", "readme.txt", "b.xdb"].map(Path::new)).is_ok());
  }
}
