use std::borrow::Cow;
use std::fmt::{Display, Formatter, Result as FormatResult};
use std::path::{Path, PathBuf};

use serde::de::Error as DeserializeError;
use serde::{Deserialize, Deserializer, Serialize};
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::format_path;

/// An X-Ray logical path: lower case, backslash separated, with no empty, `.` or `..` component and no colon.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(transparent)]
#[cfg_attr(feature = "typescript-bindings", specta(transparent))]
pub struct XrayLogicalPath(String);

impl XrayLogicalPath {
  /// Normalizes a reference into an engine identity.
  ///
  /// # Errors
  ///
  /// Returns an error when the path is empty or holds an empty, `.` or `..` component or a colon.
  pub fn new(path: &str) -> XrfResult<Self> {
    Ok(Self(normalize(path)?.into_owned()))
  }

  /// Wraps a string [`normalize`] already produced.
  pub(crate) fn from_normalized(path: String) -> Self {
    debug_assert_eq!(
      normalize(&path).ok().as_deref(),
      Some(path.as_str()),
      "from_normalized was handed a path normalization would have changed"
    );

    Self(path)
  }

  /// The normalized path, for lookups and messages.
  pub fn as_str(&self) -> &str {
    &self.0
  }

  /// Converts this engine identity to a host path relative to a trusted root.
  pub fn to_host_relative_path(&self) -> PathBuf {
    resolve_host_relative(&self.0)
  }

  /// Appends a component below this path.
  ///
  /// # Errors
  ///
  /// Returns an error when the result is not a valid logical path.
  pub fn join(&self, component: &str) -> XrfResult<Self> {
    Ok(Self(join(&self.0, component)?))
  }

  /// The directory holding this path, or `None` when it names a top-level entry.
  pub fn parent(&self) -> Option<Self> {
    self.0.rsplit_once('\\').map(|(parent, _)| Self(parent.to_string()))
  }

  /// The final component, which for a file is its name and extension.
  pub fn file_name(&self) -> &str {
    self.0.rsplit_once('\\').map_or(self.0.as_str(), |(_, name)| name)
  }

  /// Whether the path carries `extension`, which is compared without case.
  pub fn has_extension(&self, extension: XrayExtension) -> bool {
    extension.matches(&self.0)
  }

  /// Whether this path sits under `prefix`, matching on component boundaries.
  ///
  /// # Errors
  ///
  /// Returns an error when `prefix` is not a valid logical path.
  pub fn is_under(&self, prefix: &str) -> XrfResult<bool> {
    Ok(is_component_prefix(&self.0, &normalize(prefix)?))
  }

  /// Whether this path ends with `suffix`, matching on component boundaries so `myparticles.xr` does not end with
  /// `particles.xr`.
  ///
  /// # Errors
  ///
  /// Returns an error when `suffix` is not a valid logical path.
  pub fn ends_with(&self, suffix: &str) -> XrfResult<bool> {
    let suffix: Cow<'_, str> = normalize(suffix)?;

    Ok(
      self
        .0
        .strip_suffix(suffix.as_ref())
        .is_some_and(|rest| rest.is_empty() || rest.ends_with('\\')),
    )
  }

  /// This path relative to `prefix`, or `None` when it does not sit under it.
  ///
  /// # Errors
  ///
  /// Returns an error when `prefix` is not a valid X-Ray logical path.
  pub fn strip_prefix(&self, prefix: &str) -> XrfResult<Option<&str>> {
    let prefix: Cow<'_, str> = normalize(prefix)?;

    if !is_component_prefix(&self.0, &prefix) {
      return Ok(None);
    }

    // Equal paths leave nothing, which is a directory naming itself rather than a file under one.
    Ok(Some(self.0[prefix.len()..].trim_start_matches('\\')))
  }

  /// Normalizes a path into the canonical X-Ray logical form: lower case, backslash separated, no leading or trailing
  /// separator.
  ///
  /// # Errors
  ///
  /// Returns an error when the path contains an empty, `.` or `..` component or a colon.
  pub fn normalize(path: &str) -> XrfResult<String> {
    Ok(normalize(path)?.into_owned())
  }

  /// Whether a logical path sits under a prefix, matching on component boundaries so `configs_backup` does not match
  /// `configs`.
  pub fn is_component_prefix(path: &str, prefix: &str) -> bool {
    is_component_prefix(path, prefix)
  }
}

impl<'de> Deserialize<'de> for XrayLogicalPath {
  /// Normalizes what is read as [`Self::new`] does, refusing what it refuses.
  fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
    Self::new(&String::deserialize(deserializer)?).map_err(D::Error::custom)
  }
}

impl Display for XrayLogicalPath {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
    formatter.write_str(&self.0)
  }
}

/// Whether a logical path sits under a prefix, matching on component boundaries so `configs_backup` does not match
/// `configs`. Behind [`XrayLogicalPath::is_component_prefix`]. Both arguments are expected to be normalized already.
pub(crate) fn is_component_prefix(path: &str, prefix: &str) -> bool {
  path == prefix || path.strip_prefix(prefix).is_some_and(|rest| rest.starts_with('\\'))
}

/// Normalizes a path, borrowing it when it is already canonical.
pub(crate) fn normalize(path: &str) -> XrfResult<Cow<'_, str>> {
  if is_canonical(path) {
    validate_components(path, path)?;

    return Ok(Cow::Borrowed(path));
  }

  // ASCII only, as the engine's `xr_fs_strlwr` folds in the "C" locale.
  let rewritten: String = path.replace('/', "\\").to_ascii_lowercase();
  let trimmed: &str = rewritten.trim_matches('\\');

  validate_components(trimmed, path)?;

  Ok(Cow::Owned(trimmed.to_string()))
}

/// Whether a path is already in the form [`normalize`] would produce.
fn is_canonical(path: &str) -> bool {
  !path.is_empty()
    && !path.starts_with('\\')
    && !path.ends_with('\\')
    && !path
      .chars()
      .any(|character| character == '/' || character.is_ascii_uppercase())
}

/// Rejects a path whose components the engine cannot address.
///
/// A colon is refused because Windows reads `c:` as a drive, which makes a host path built from the components discard
/// the root it is joined to.
fn validate_components(normalized: &str, original: &str) -> XrfResult<()> {
  if normalized.is_empty()
    || normalized
      .split('\\')
      .any(|part| part.is_empty() || matches!(part, "." | "..") || part.contains(':'))
  {
    return Err(XrfError::invalid(format!("invalid X-Ray logical path: {original}")));
  }

  Ok(())
}

/// Normalizes a mount's logical base, where empty means the whole root rather than an invalid path.
///
/// # Errors
///
/// Returns an error when a non-empty base is not a valid logical path.
pub(crate) fn normalize_base(base: &str) -> XrfResult<String> {
  if base.is_empty() {
    return Ok(String::new());
  }

  Ok(normalize(base)?.into_owned())
}

/// Converts a root-relative host path into the canonical X-Ray logical path used for indexing.
pub(crate) fn normalize_host_relative(path: &Path) -> XrfResult<String> {
  let path: &str = path.to_str().ok_or_else(|| {
    XrfError::invalid(format!(
      "directory asset path is not valid UTF-8: {}",
      format_path(path)
    ))
  })?;

  Ok(normalize(path)?.into_owned())
}

/// Converts an engine identity into a host path relative to a source root.
pub(crate) fn resolve_host_relative(logical_path: &str) -> PathBuf {
  logical_path.split('\\').collect()
}

pub(crate) fn join(prefix: &str, path: &str) -> XrfResult<String> {
  let joined: Cow<'_, str> = match (prefix.is_empty(), path.is_empty()) {
    (true, true) => normalize("")?,
    (true, false) => normalize(path)?,
    (false, true) => normalize(prefix)?,
    (false, false) => Cow::Owned(normalize(&format!("{prefix}\\{path}"))?.into_owned()),
  };

  Ok(joined.into_owned())
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};

  use super::{XrayExtension, XrayLogicalPath, join, normalize, normalize_host_relative, resolve_host_relative};

  #[test]
  fn normalizes_case_and_separators() {
    assert_eq!(normalize("Configs/System.LTX").expect("valid"), "configs\\system.ltx");
    assert_eq!(normalize("\\configs\\").expect("valid"), "configs");
  }

  #[test]
  fn folds_only_ascii_letters_as_the_engine_does() {
    // `xr_fs_strlwr` is the C runtime's `_strlwr` in the "C" locale the engine never leaves, so a Cyrillic capital
    // names another file than its lowercase, and a path holding one is already canonical.
    assert_eq!(
      normalize("Textures\\Текстура.DDS").expect("valid"),
      "textures\\Текстура.dds"
    );
    assert_ne!(
      normalize("textures\\Текстура.dds").expect("valid"),
      normalize("textures\\текстура.dds").expect("valid")
    );
    assert!(matches!(
      normalize("textures\\Текстура.dds"),
      Ok(std::borrow::Cow::Borrowed(_))
    ));
  }

  #[test]
  fn rejects_traversal_and_empty_components() {
    assert!(normalize("configs\\..\\textures").is_err());
    assert!(normalize("configs\\\\system.ltx").is_err());
    assert!(normalize("").is_err());
  }

  #[test]
  fn rejects_a_drive_or_stream_colon() {
    // `c:` would turn the host path into a drive-relative one that discards the root it is joined to.
    for path in ["c:\\victim", "c:victim", "textures\\ui\\sheet.dds:stream"] {
      assert!(
        XrayLogicalPath::new(path).is_err(),
        "'{path}' must not be a logical path"
      );
    }
  }

  #[test]
  fn joins_either_side_being_empty() {
    assert_eq!(join("configs", "system.ltx").expect("valid"), "configs\\system.ltx");
    assert_eq!(join("", "system.ltx").expect("valid"), "system.ltx");
    assert_eq!(join("configs", "").expect("valid"), "configs");
  }

  #[test]
  fn converts_an_identity_into_a_host_relative_path() {
    // Built from components, so the platform inserts its own separator. A `\`-joined literal is one filename on Linux,
    // which would create a file called `configs\system.ltx` instead of one inside `configs`.
    assert_eq!(
      XrayLogicalPath::new("configs\\system.ltx")
        .expect("valid logical path")
        .to_host_relative_path(),
      Path::new("configs").join("system.ltx")
    );
    assert_eq!(
      XrayLogicalPath::new("system.ltx")
        .expect("valid logical path")
        .to_host_relative_path(),
      Path::new("system.ltx")
    );
    assert_eq!(
      normalize_host_relative(&resolve_host_relative("configs\\weapons\\ak74.ltx")).expect("valid"),
      "configs\\weapons\\ak74.ltx",
      "crossing to a host path and back is lossless"
    );
  }

  #[test]
  fn converts_a_host_relative_path_into_an_identity() {
    assert_eq!(
      normalize_host_relative(&PathBuf::from("Configs").join("System.ltx")).expect("valid"),
      "configs\\system.ltx"
    );
  }

  #[test]
  fn normalizes_a_typed_path_on_construction() {
    let path: XrayLogicalPath = XrayLogicalPath::new("Configs/System.LTX").expect("valid");

    assert_eq!(path.as_str(), "configs\\system.ltx");
    assert_eq!(path.to_string(), "configs\\system.ltx");
    assert!(XrayLogicalPath::new("configs\\..\\system.ltx").is_err());
  }

  #[test]
  fn answers_its_parent_and_name() {
    let nested: XrayLogicalPath = XrayLogicalPath::new("configs\\weapons\\w_ak74.ltx").expect("valid");

    assert_eq!(nested.file_name(), "w_ak74.ltx");
    assert_eq!(
      nested.parent().map(|parent| parent.as_str().to_string()),
      Some(String::from("configs\\weapons"))
    );

    let top_level: XrayLogicalPath = XrayLogicalPath::new("system.ltx").expect("valid");

    assert_eq!(top_level.file_name(), "system.ltx");
    assert_eq!(top_level.parent(), None);
  }

  #[test]
  fn matches_an_extension_without_case_and_a_prefix_by_component() {
    let path: XrayLogicalPath = XrayLogicalPath::new("configs\\system.ltx").expect("valid");

    assert!(path.has_extension(XrayExtension::Ltx));
    assert!(path.is_under("configs").expect("valid prefix"));
    assert!(!path.is_under("configs_backup").expect("valid prefix"));
  }

  #[test]
  fn matches_a_suffix_only_on_a_component_boundary() {
    let path: XrayLogicalPath = XrayLogicalPath::new("particles\\particles.xr").expect("valid");

    assert!(path.ends_with("particles.xr").expect("valid suffix"));
    assert!(path.ends_with("Particles\\Particles.XR").expect("valid suffix"));
    assert!(
      !XrayLogicalPath::new("myparticles.xr")
        .expect("valid")
        .ends_with("particles.xr")
        .expect("valid suffix")
    );
  }

  #[test]
  fn strips_a_prefix_only_on_a_component_boundary() {
    let path: XrayLogicalPath = XrayLogicalPath::new("translations\\st_dialogs.json").expect("valid");

    assert_eq!(
      path.strip_prefix("translations").expect("valid prefix"),
      Some("st_dialogs.json")
    );

    // The trap this closes. `str::strip_prefix` succeeds on a sibling directory whose name merely
    // starts the same way and leaves `_old\st_dialogs.json`, which names nothing.
    let sibling: XrayLogicalPath = XrayLogicalPath::new("translations_old\\st_dialogs.json").expect("valid");

    assert_eq!(sibling.strip_prefix("translations").expect("valid prefix"), None);
    assert_eq!(
      sibling.as_str().strip_prefix("translations"),
      Some("_old\\st_dialogs.json"),
      "documents what the plain string operation answers, which is why this method exists"
    );
  }

  #[test]
  fn strips_a_prefix_naming_the_path_itself_to_nothing() {
    let path: XrayLogicalPath = XrayLogicalPath::new("configs\\text").expect("valid");

    assert_eq!(path.strip_prefix("configs\\text").expect("valid prefix"), Some(""));
    assert_eq!(path.strip_prefix("configs").expect("valid prefix"), Some("text"));
    assert_eq!(path.strip_prefix("textures").expect("valid prefix"), None);
  }

  #[test]
  fn joins_below_itself() {
    let directory: XrayLogicalPath = XrayLogicalPath::new("configs\\weapons").expect("valid");

    assert_eq!(
      directory.join("w_ak74.ltx").expect("valid").as_str(),
      "configs\\weapons\\w_ak74.ltx"
    );
  }

  #[test]
  fn answers_the_same_on_every_platform_where_std_path_would_not() {
    // The portability contract. On Linux `std::path` treats `configs\weapons\w_ak74.ltx` as one component.
    let path: XrayLogicalPath = XrayLogicalPath::new("configs\\weapons\\w_ak74.ltx").expect("valid");
    let as_host_path: &Path = Path::new(path.as_str());

    assert_eq!(path.file_name(), "w_ak74.ltx");
    assert_eq!(
      path.parent().expect("nested path has a parent").as_str(),
      "configs\\weapons"
    );
    assert!(path.is_under("configs").expect("valid prefix"));

    // Separators come in either way and leave as `\`, so a host path built with `/` addresses the same asset.
    assert_eq!(
      XrayLogicalPath::new("configs/weapons/w_ak74.ltx").expect("valid"),
      path,
      "a forward-slash reference names the same engine asset"
    );
    assert_eq!(
      normalize_host_relative(&PathBuf::from("configs").join("weapons").join("w_ak74.ltx")).expect("valid"),
      path.as_str(),
      "a host relative path indexes to the same identity whichever separator the platform used"
    );

    // Left as a marker of why the type exists: on Windows these agree, on Linux they do not.
    assert_eq!(as_host_path.extension().and_then(|value| value.to_str()), Some("ltx"));
  }
}
