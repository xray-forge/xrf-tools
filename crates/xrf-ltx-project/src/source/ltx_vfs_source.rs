use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_ltx::{Ltx, LtxDocument, LtxDocumentSource, LtxIncludeMask};
use xrf_text::XrayEncoding;
use xrf_vfs::{XrayLogicalPath, XraySearch};

use crate::project::LtxReadCounters;
use crate::source::LtxListingCache;

/// Document source over a search, so a search that records its reads records configs too.
pub(crate) struct LtxVfsSource<'a> {
  search: XraySearch,
  /// Counters of reads and parses, when a project keeps them.
  counters: Option<&'a LtxReadCounters>,
  /// Directory listings shared between a project's sources.
  listings: Option<&'a LtxListingCache>,
}

impl<'a> LtxVfsSource<'a> {
  pub(crate) fn new(search: XraySearch) -> Self {
    Self {
      counters: None,
      listings: None,
      search,
    }
  }

  /// Creates a source that counts every read and parse it performs.
  pub(crate) fn new_counted(search: XraySearch, counters: &'a LtxReadCounters) -> Self {
    Self {
      counters: Some(counters),
      listings: None,
      search,
    }
  }

  /// Uses a cache of directory listings shared with other sources over the same search.
  pub(crate) fn with_listings(mut self, listings: &'a LtxListingCache) -> Self {
    self.listings = Some(listings);
    self
  }

  /// Reads the text of one file, whose bytes nothing keeps.
  pub(crate) fn read_text(&self, logical_path: &str) -> XrfResult<String> {
    let bytes: Vec<u8> = self.search.read(logical_path)?;

    if let Some(counters) = self.counters {
      counters.record_read(bytes.len() as u64);
      counters.record_parse();
    }

    Ok(XrayEncoding::WINDOWS_1251.decode(&bytes)?)
  }

  /// Reads one config as a document, cached as the VFS snapshot's policy says.
  pub(crate) fn read_document(&self, logical_path: &str) -> XrfResult<Arc<LtxDocument>> {
    let Some(asset) = self.search.find(logical_path)? else {
      // `NotFound`, as from a VFS read, tells a missing config from a broken one.
      return Err(XrfError::not_found(format!(
        "no config '{logical_path}' in the searched sources"
      )));
    };

    self.search.read_parsed(&asset, |bytes| {
      if let Some(counters) = self.counters {
        counters.record_read(bytes.len() as u64);
        counters.record_parse();
      }

      Ltx::read_document_from_str(&XrayEncoding::WINDOWS_1251.decode(&bytes)?)
    })
  }

  /// Returns the files a config's include statements name, without lowering its sections.
  pub(crate) fn read_included(&self, logical_path: &str) -> XrfResult<Vec<String>> {
    if let Some(counters) = self.counters {
      counters.record_include_scan();
    }

    Ok(
      self
        .read_document(logical_path)?
        .list_included()
        .into_iter()
        .map(String::from)
        .collect(),
    )
  }

  /// Returns the sorted file names directly in `directory`, listed by the search on every call.
  fn list_file_names_uncached(&self, directory: &str) -> XrfResult<Vec<String>> {
    let mut names: Vec<String> = self
      .search
      .list_children(directory)?
      .files
      .into_iter()
      .map(|location| String::from(location.get_logical_path().file_name()))
      .collect();

    names.sort();

    Ok(names)
  }
}

impl LtxDocumentSource for LtxVfsSource<'_> {
  fn read_document(&self, logical_path: &str) -> XrfResult<Option<Arc<LtxDocument>>> {
    if self.search.find(logical_path)?.is_none() {
      return Ok(None);
    }

    self.read_document(logical_path).map(Some)
  }

  /// A config is generated when a `.ts` file is beside its place, and left out when the search ignores it.
  fn is_accounted_for(&self, logical_path: &str) -> XrfResult<bool> {
    if self.search.find(logical_path)?.is_some() || self.search.is_ignored(logical_path)? {
      return Ok(true);
    }

    match logical_path.strip_suffix(XrayExtension::Ltx.as_str()) {
      Some(stem) => Ok(
        self
          .search
          .find(&format!("{stem}{}", XrayExtension::Ts.as_str()))?
          .is_some(),
      ),
      None => Ok(false),
    }
  }

  /// Resolves the statement against the logical directory of the config that wrote it, with either slash as a
  /// separator.
  fn resolve_include(&self, directory: &str, statement: &str) -> XrfResult<Vec<String>> {
    let directory: String = directory.replace('/', "\\");
    let statement: String = statement.replace('/', "\\");
    let joined: String = if directory.is_empty() {
      statement
    } else {
      format!("{directory}\\{statement}")
    };
    let normalized: String = XrayLogicalPath::normalize(&joined)?;

    if !LtxIncludeMask::is_mask(&normalized) {
      return Ok(vec![normalized]);
    }

    let (prefix, mask) = normalized.rsplit_once('\\').unwrap_or(("", &normalized));

    // `#include "sections\*.ltx"` means that one directory, not the ones below it.
    let mut resolved: Vec<String> = self
      .search
      .list_children(prefix)?
      .files
      .into_iter()
      .filter(|location| LtxIncludeMask::matches(location.get_logical_path().file_name().as_bytes(), mask.as_bytes()))
      .map(|location| String::from(location.get_logical_path().as_str()))
      .collect();

    // Sorted so section merging is deterministic.
    resolved.sort();

    Ok(resolved)
  }

  fn list_file_names(&self, directory: &str) -> XrfResult<Vec<String>> {
    match self.listings {
      Some(listings) => Ok(
        listings
          .get_or_list(directory, || self.list_file_names_uncached(directory))?
          .to_vec(),
      ),
      None => self.list_file_names_uncached(directory),
    }
  }
}
