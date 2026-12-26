use std::borrow::Cow;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use xrf_error::XrfResult;

use crate::mount::XrayMountId;
use crate::path::{is_component_prefix, join, normalize, normalize_base};
use crate::source::{XrayAssetSource, XraySourceKind};

/// Source mounted at a logical base.
///
/// The base prefixes source-relative paths: an empty one mounts a complete root, and `configs\weapons` mounts only that
/// subtree. A clone shares the source and its index.
#[derive(Clone, Debug)]
pub struct XrayMount {
  id: XrayMountId,
  /// Number of the opened source, unique in the process and shared by clones of the mount.
  opening: u64,
  base: String,
  /// Label from the plan; `None` for a source mounted by hand.
  origin: Option<String>,
  source: Arc<dyn XrayAssetSource>,
}

impl XrayMount {
  /// Creates a mount at a logical base, empty for a complete root.
  ///
  /// # Errors
  ///
  /// Returns an error when a non-empty base is not a valid X-Ray logical path.
  pub fn new(id: XrayMountId, base: &str, source: Box<dyn XrayAssetSource>) -> XrfResult<Self> {
    static OPENINGS: AtomicU64 = AtomicU64::new(0);

    Ok(Self {
      base: normalize_base(base)?,
      id,
      opening: OPENINGS.fetch_add(1, Ordering::Relaxed),
      origin: None,
      source: Arc::from(source),
    })
  }

  /// Returns the mount with a changed copy of its source, keeping its id, base, origin and opening, so retained values
  /// of unchanged files stay valid.
  pub(crate) fn with_source(&self, source: Box<dyn XrayAssetSource>) -> Self {
    Self {
      base: self.base.clone(),
      id: self.id,
      opening: self.opening,
      origin: self.origin.clone(),
      source: Arc::from(source),
    }
  }

  /// Returns the identity of this mount within its VFS, used by scopes.
  pub fn get_id(&self) -> XrayMountId {
    self.id
  }

  /// Returns the number of the opened source, unique in the process. An id or root path is not enough: two forks may
  /// mount different sources at one id, and two single volumes of one directory share a root path.
  pub(crate) fn get_opening(&self) -> u64 {
    self.opening
  }

  /// Returns the label of the plan that produced this mount: an `fsgame.ltx` alias such as `$game_data$`, or `root` or
  /// `volumes` for a path named directly.
  ///
  /// `None` for a source mounted by hand. A mount reused by a later plan keeps its first label.
  pub fn get_origin(&self) -> Option<&str> {
    self.origin.as_deref()
  }

  /// Records the plan's label, unless the mount already has one.
  pub(crate) fn set_origin(&mut self, origin: &str) {
    self.origin.get_or_insert_with(|| origin.to_string());
  }

  /// Returns the normalized logical base assigned to this mount.
  pub fn get_base(&self) -> &str {
    &self.base
  }

  /// Returns whether the mount stores loose files or archive entries.
  pub fn get_kind(&self) -> XraySourceKind {
    self.source.get_kind()
  }

  /// Returns whether a commit may write, create and delete files in this mount.
  pub fn is_writable(&self) -> bool {
    self.source.is_writable()
  }

  /// Returns the source label used in diagnostics.
  pub fn get_label(&self) -> &str {
    self.source.get_label()
  }

  /// Returns the mounted source.
  pub fn get_source(&self) -> &dyn XrayAssetSource {
    self.source.as_ref()
  }

  /// Converts a logical path to a source-relative path, or returns `None` when it is outside the mount's base.
  ///
  /// The result borrows from the caller's path, because this runs once per mount on every lookup.
  pub(crate) fn to_source_path<'a>(&self, logical_path: &'a str) -> Option<&'a str> {
    if self.base.is_empty() {
      return Some(logical_path);
    }

    if !is_component_prefix(logical_path, &self.base) {
      return None;
    }

    Some(logical_path[self.base.len()..].trim_start_matches('\\'))
  }

  /// Prefixes a source-relative path with this mount's base.
  ///
  /// A normalized path of a root mount is borrowed, because listings call this once per entry.
  pub(crate) fn to_logical_path<'a>(&self, source_path: &'a str) -> XrfResult<Cow<'a, str>> {
    if self.base.is_empty() {
      return normalize(source_path);
    }

    Ok(Cow::Owned(join(&self.base, source_path)?))
  }

  /// Prefixes a path the source listed with this mount's base, without validating it again, because sources list
  /// normalized paths ([`XrayAssetSource::list_entries`]).
  pub(crate) fn to_listed_logical_path<'a>(&self, source_path: &'a str) -> Cow<'a, str> {
    debug_assert!(
      normalize(source_path).is_ok_and(|normalized| normalized == source_path),
      "a source listed '{source_path}', which is not a normalized logical path"
    );

    if self.base.is_empty() {
      Cow::Borrowed(source_path)
    } else {
      Cow::Owned(format!("{}\\{source_path}", self.base))
    }
  }

  /// Converts a scope prefix to a source-relative one.
  ///
  /// Returns `None` when the scope cannot overlap this mount, and `Some(None)` when every source entry qualifies.
  pub(crate) fn to_source_prefix(&self, logical_prefix: Option<&str>) -> Option<Option<String>> {
    let Some(prefix) = logical_prefix else {
      return Some(None);
    };

    if self.base.is_empty() {
      return Some(Some(prefix.to_string()));
    }

    // The prefix is inside this mount, so only the part below the base applies.
    if let Some(inner) = self.to_source_path(prefix) {
      return Some(if inner.is_empty() {
        None
      } else {
        Some(inner.to_string())
      });
    }

    // The base is inside the prefix, so the whole mount qualifies.
    if is_component_prefix(&self.base, prefix) {
      return Some(None);
    }

    None
  }
}
