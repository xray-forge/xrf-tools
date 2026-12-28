use std::path::{Path, PathBuf};

use serde::Serialize;
use xrf_error::{XrfError, XrfResult};
use xrf_hash::{ContentKey, DigestHex};

/// Convention of every provenance sidecar, JSON beside the file it describes with `.xrf.json` added to the name.
///
/// Sources are named by file name and digest (`ContentKey`), never by a host path.
pub struct ProvenanceSidecar;

impl ProvenanceSidecar {
  /// Suffix added to the file's name, as in `<name>.object.xrf.json` and `<name>.level.xrf.json`.
  pub const SUFFIX: &'static str = ".xrf.json";

  /// Returns the sidecar path of the file at `path`, `<path>.xrf.json`.
  pub fn get_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();

    name.push(Self::SUFFIX);

    PathBuf::from(name)
  }

  /// Returns the file described by the sidecar at `path`, or `None` where `path` names no sidecar.
  ///
  /// The suffix is matched in any case.
  pub(crate) fn get_described(path: &Path) -> Option<PathBuf> {
    let name: &str = path.file_name()?.to_str()?;
    let stem: usize = name.len().checked_sub(Self::SUFFIX.len())?;

    (stem > 0 && name.get(stem..)?.eq_ignore_ascii_case(Self::SUFFIX)).then(|| path.with_file_name(&name[..stem]))
  }

  /// Returns the file name of `path`, which names a source the same wherever the file stands.
  pub fn format_source_name(path: &Path) -> String {
    path
      .file_name()
      .map(|name| name.to_string_lossy().into_owned())
      .unwrap_or_default()
  }

  /// Returns the digest of `bytes` (`ContentKey`) as lowercase hex, the name of a source in a sidecar.
  pub fn get_digest_hex(bytes: &[u8]) -> String {
    Self::format_hex(&ContentKey::of(bytes))
  }

  /// Formats bytes as lowercase hex.
  pub fn format_hex(bytes: &[u8]) -> String {
    DigestHex(bytes).to_string()
  }

  /// Formats the text of a sidecar.
  ///
  /// # Errors
  ///
  /// Returns an error when the value does not serialise, which a provenance always does.
  pub fn format_json<T: Serialize>(value: &T) -> XrfResult<String> {
    serde_json::to_string_pretty(value)
      .map_err(|error| XrfError::serialization(format!("Provenance did not serialise: {error}")))
  }
}
