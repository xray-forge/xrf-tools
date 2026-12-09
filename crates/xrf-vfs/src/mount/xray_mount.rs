use std::borrow::Cow;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use xrf_error::XrfResult;

use crate::mount::XrayMountId;
use crate::path::{is_component_prefix, join, normalize, normalize_base};
use crate::source::{XrayAssetSource, XraySourceKind};

/// One source mounted at a logical base.
///
/// The base maps source-relative paths into the engine namespace. An empty base mounts a complete root; a base such as
/// `configs\weapons` mounts only that logical subtree. A clone shares the source, and with it the index read for it.
#[derive(Clone, Debug)]
pub struct XrayMount {
  id: XrayMountId,
  /// Which opening of a source this mount holds, unique in the process and shared by its clones.
  opening: u64,
  base: String,
  /// How the plan that produced this mount described it, absent for a source mounted by hand.
  origin: Option<String>,
  source: Arc<dyn XrayAssetSource>,
}

impl XrayMount {
  /// Creates a mount at a logical base, using an empty base for a complete root.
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

  /// The same mount reading a changed copy of its source: the same id, base and origin, and the same opening, since
  /// every copy the change left alone is the copy it was.
  pub(crate) fn with_source(&self, source: Box<dyn XrayAssetSource>) -> Self {
    Self {
      base: self.base.clone(),
      id: self.id,
      opening: self.opening,
      origin: self.origin.clone(),
      source: Arc::from(source),
    }
  }

  /// Stable identity of this mount within its VFS, for scoping.
  pub fn get_id(&self) -> XrayMountId {
    self.id
  }

  /// Names the opened source this mount reads, apart from every other opening in the process: two forks may mount
  /// different sources at one id, and two single volumes of one directory share a root path.
  pub(crate) fn get_opening(&self) -> u64 {
    self.opening
  }

  /// How the plan that produced this mount described it: an `fsgame.ltx` alias such as `$game_data$`, or the
  /// constructor that planned it, as `root` or `volumes` for a path a person named directly.
  ///
  /// `None` for a source mounted by hand. A planned path an earlier plan already opened keeps that plan's name for it,
  /// because reuse does not re-decide why the mount exists.
  pub fn get_origin(&self) -> Option<&str> {
    self.origin.as_deref()
  }

  /// Records how a plan described this mount, keeping whatever an earlier plan already named it.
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

  /// Returns whether writes through this mount can update existing entries.
  pub fn is_writable(&self) -> bool {
    self.source.is_writable()
  }

  /// Returns the source label used in diagnostics.
  pub fn get_label(&self) -> &str {
    self.source.get_label()
  }

  /// Borrows the mounted source for source-specific inspection.
  pub fn get_source(&self) -> &dyn XrayAssetSource {
    self.source.as_ref()
  }

  /// Converts a logical path to a source-relative path, or returns `None` when it lies outside the mount's base.
  ///
  /// Always a borrow of the caller's path: a root mount's source path *is* the logical path, and a based mount's is a
  /// tail of it. This runs once per mount on every lookup.
  pub(crate) fn to_source_path<'a>(&self, logical_path: &'a str) -> Option<&'a str> {
    if self.base.is_empty() {
      return Some(logical_path);
    }

    if !is_component_prefix(logical_path, &self.base) {
      return None;
    }

    Some(logical_path[self.base.len()..].trim_start_matches('\\'))
  }

  /// Applies this mount's base to a source-relative path.
  ///
  /// Borrowed for a root mount, where the source path already *is* the logical path — enumeration calls this once per
  /// entry, so copying each one to say nothing was the bulk of its allocation.
  pub(crate) fn to_logical_path<'a>(&self, source_path: &'a str) -> XrfResult<Cow<'a, str>> {
    if self.base.is_empty() {
      return normalize(source_path);
    }

    Ok(Cow::Owned(join(&self.base, source_path)?))
  }

  /// Applies this mount's base to a path its source listed, which is already normalized, as the source contract has it
  /// ([`XrayAssetSource::list_entries`]), so a listing does not validate every entry again.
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

  /// Translates a scope prefix into the source's namespace.
  ///
  /// Returns `None` when the scope cannot overlap this mount, and `Some(None)` when every source entry qualifies.
  pub(crate) fn to_source_prefix(&self, logical_prefix: Option<&str>) -> Option<Option<String>> {
    let Some(prefix) = logical_prefix else {
      return Some(None);
    };

    if self.base.is_empty() {
      return Some(Some(prefix.to_string()));
    }

    // The prefix reaches into this mount, so narrow it to the part below the base.
    if let Some(inner) = self.to_source_path(prefix) {
      return Some(if inner.is_empty() {
        None
      } else {
        Some(inner.to_string())
      });
    }

    // The base sits inside the requested prefix, so the whole mount qualifies.
    if is_component_prefix(&self.base, prefix) {
      return Some(None);
    }

    None
  }
}
