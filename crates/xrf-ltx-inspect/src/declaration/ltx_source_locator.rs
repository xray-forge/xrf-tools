use std::borrow::Cow;
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_ltx::{LtxDocument, LtxDocumentSource, LtxFieldOrigin, LtxResolution};

use crate::declaration::LtxSourceLocation;
use crate::structure::LtxDocumentScan;

/// Finds the statement that wrote a resolved value.
pub(crate) struct LtxSourceLocator<'a> {
  /// Engine identity of the resolved entry point.
  entry: &'a str,
  resolution: &'a LtxResolution,
  source: &'a dyn LtxDocumentSource,
}

impl<'a> LtxSourceLocator<'a> {
  /// Creates a locator over the resolution of `entry` and the source of its configs.
  pub(crate) fn new(entry: &'a str, resolution: &'a LtxResolution, source: &'a dyn LtxDocumentSource) -> Self {
    Self {
      entry,
      resolution,
      source,
    }
  }

  /// Returns the line that writes `key`, in an ancestor when it is inherited, or the section's header when there is no
  /// key or nothing writes it.
  pub(crate) fn find(&self, section: &str, key: Option<&str>) -> XrfResult<Option<LtxSourceLocation>> {
    if let Some(key) = key
      && let Some(location) = self.find_key(section, key)?
    {
      return Ok(Some(location));
    }

    let Some(file) = self.get_declaring_file(section) else {
      return Ok(None);
    };

    self.find_in(file, |document| {
      LtxDocumentScan::find_section_header_line(document, section)
    })
  }

  /// Returns the line that writes `key` in the config its origin names, searching the section's lineage.
  fn find_key(&self, section: &str, key: &str) -> XrfResult<Option<LtxSourceLocation>> {
    let Some(file) = self
      .resolution
      .get_origin(section, key)
      .and_then(LtxFieldOrigin::get_file)
    else {
      return Ok(None);
    };
    let lineage: Vec<&str> = self.resolution.provenance.list_lineage(section, key);

    self.find_in(&self.complete_path(section, file), |document| {
      lineage
        .iter()
        .find_map(|section| LtxDocumentScan::find_section_key_line(document, section, key))
    })
  }

  /// Returns the config whose header declares `section`, where the dialect recorded one.
  fn get_declaring_file(&self, section: &str) -> Option<&'a str> {
    self.resolution.ltx.section(section).and_then(|it| it.get_origin())
  }

  /// Completes `file`, the origin of a field of `section`, into an engine identity.
  ///
  /// A dialect that ranks statements records only the file name. It means the config declaring the section when the
  /// names match, and otherwise a patch file beside the entry point.
  fn complete_path<'f>(&self, section: &str, file: &'f str) -> Cow<'f, str>
  where
    'a: 'f,
  {
    if file.contains('\\') {
      return Cow::Borrowed(file);
    }

    if let Some(declaring) = self.get_declaring_file(section)
      && Self::split_name(declaring).1.eq_ignore_ascii_case(file)
    {
      return Cow::Borrowed(declaring);
    }

    Cow::Owned(format!("{}{file}", Self::split_name(self.entry).0))
  }

  /// Splits an engine identity into its directory, separator included, and its file name.
  fn split_name(path: &str) -> (&str, &str) {
    path.split_at(path.rfind('\\').map_or(0, |separator| separator + 1))
  }

  /// Runs `find` over the document of `file` and returns its line as a location.
  fn find_in(
    &self,
    file: &str,
    find: impl FnOnce(&LtxDocument) -> Option<u32>,
  ) -> XrfResult<Option<LtxSourceLocation>> {
    let document: Option<Arc<LtxDocument>> = self.source.read_document(file)?;

    Ok(
      document
        .and_then(|document| find(&document))
        .map(|line| LtxSourceLocation {
          file: String::from(file),
          line,
        }),
    )
  }
}
