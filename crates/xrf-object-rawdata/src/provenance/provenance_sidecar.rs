use std::path::{Path, PathBuf};

use serde::Serialize;
use xrf_error::{XrfError, XrfResult};
use xrf_hash::{ContentKey, DigestHex};

/// The convention every provenance sidecar follows: JSON beside the file it describes, named after it
/// with `.xrf.json` added, and sources named by their file name and digest (`ContentKey`), never by a host path.
pub struct ProvenanceSidecar;

impl ProvenanceSidecar {
  /// What a sidecar's name adds to its file's: `<name>.object.xrf.json`, `<name>.level.xrf.json`.
  pub const SUFFIX: &'static str = ".xrf.json";

  /// Where the sidecar of the file at `path` stands: `<path>.xrf.json`, beside it.
  pub fn get_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();

    name.push(Self::SUFFIX);

    PathBuf::from(name)
  }

  /// The file the sidecar at `path` describes, its name without the suffix in any case; none where `path` names no
  /// sidecar.
  pub(crate) fn get_described(path: &Path) -> Option<PathBuf> {
    let name: &str = path.file_name()?.to_str()?;
    let stem: usize = name.len().checked_sub(Self::SUFFIX.len())?;

    (stem > 0 && name.get(stem..)?.eq_ignore_ascii_case(Self::SUFFIX)).then(|| path.with_file_name(&name[..stem]))
  }

  /// The file name of `path`, as what is compiled or decompiled from a file names it: the same wherever the file stands.
  pub fn format_source_name(path: &Path) -> String {
    path
      .file_name()
      .map(|name| name.to_string_lossy().into_owned())
      .unwrap_or_default()
  }

  /// The digest of `bytes` (`ContentKey`), lowercase hex, as a sidecar names a source by.
  pub fn get_digest_hex(bytes: &[u8]) -> String {
    Self::format_hex(&ContentKey::of(bytes))
  }

  /// Bytes as a sidecar keeps them, lowercase hex.
  pub fn format_hex(bytes: &[u8]) -> String {
    DigestHex(bytes).to_string()
  }

  /// A sidecar's text.
  ///
  /// # Errors
  ///
  /// Returns an error when the value does not serialise, which a provenance always does.
  pub fn format_json<T: Serialize>(value: &T) -> XrfResult<String> {
    serde_json::to_string_pretty(value)
      .map_err(|error| XrfError::serialization(format!("Provenance did not serialise: {error}")))
  }
}
