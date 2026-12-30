use xrf_collections::{HashMap, HashSet};
use xrf_error::XrfResult;
use xrf_job::parallel::prelude::*;
use xrf_ltx::{Ltx, LtxDocumentSource};
use xrf_vfs::XrayLogicalPath;

use crate::source::LtxVfsSource;

/// Configs that each config includes, as their `#include` statements name them.
pub(crate) struct LtxIncludeGraph<'a> {
  configs: &'a [XrayLogicalPath],
  /// Included configs by the one that includes them; one whose includes cannot be read is absent.
  included: HashMap<&'a XrayLogicalPath, Vec<XrayLogicalPath>>,
}

impl<'a> LtxIncludeGraph<'a> {
  /// Reads the includes of `configs`.
  pub(crate) fn read(configs: &'a [XrayLogicalPath], source: &LtxVfsSource<'_>) -> Self {
    // In parallel, since parsing every config for its includes takes over 0.5 of opening a project. The document cache
    // loads a config once, even when two threads miss it together.
    let included: Vec<(&XrayLogicalPath, Vec<XrayLogicalPath>)> = configs
      .par_iter()
      .filter_map(|path| Some((path, Self::read_included(path, source).ok()?)))
      .collect();

    Self {
      configs,
      included: included.into_iter().collect(),
    }
  }

  /// Returns the configs to resolve so that every config is read, in the order of the configs.
  ///
  /// They are the configs no other includes, one of each loop of includes that nothing else reaches, and those whose
  /// includes cannot be read, so that a verification reports the reason. A readable config of `attachments` is resolved
  /// with the config it patches.
  pub(crate) fn list_entries(&self, attachments: &[String]) -> Vec<XrayLogicalPath> {
    let attachments: HashSet<&str> = attachments.iter().map(String::as_str).collect();
    let included: HashSet<&XrayLogicalPath> = self.included.values().flatten().collect();
    let mut entries: HashSet<&XrayLogicalPath> = HashSet::default();
    let mut reached: HashSet<&XrayLogicalPath> = HashSet::default();

    for path in self.configs {
      let is_attachment: bool = attachments.contains(path.as_str());

      if !self.included.contains_key(path) || (!is_attachment && !included.contains(path)) {
        entries.insert(path);
      }

      if is_attachment || entries.contains(path) {
        self.reach([path], &mut reached);
      }
    }

    // Every config left is in a loop of includes, or reached from one.
    for path in self.configs {
      if !reached.contains(path) && self.is_including_itself(path) {
        entries.insert(path);
        self.reach([path], &mut reached);
      }
    }

    self
      .configs
      .iter()
      .filter(|path| entries.contains(path))
      .cloned()
      .collect()
  }

  /// Returns whether the includes of a config lead back to it.
  fn is_including_itself(&self, path: &XrayLogicalPath) -> bool {
    let mut reached: HashSet<&XrayLogicalPath> = HashSet::default();

    self.reach(self.included.get(path).into_iter().flatten(), &mut reached);

    reached.contains(path)
  }

  /// Adds the configs of `paths` and everything they include to `reached`.
  fn reach<'s>(
    &'s self,
    paths: impl IntoIterator<Item = &'s XrayLogicalPath>,
    reached: &mut HashSet<&'s XrayLogicalPath>,
  ) {
    let mut open: Vec<&XrayLogicalPath> = paths.into_iter().collect();

    while let Some(path) = open.pop() {
      if reached.insert(path) {
        open.extend(self.included.get(path).into_iter().flatten());
      }
    }
  }

  /// Returns the configs that the statements of one config name.
  fn read_included(path: &XrayLogicalPath, source: &LtxVfsSource<'_>) -> XrfResult<Vec<XrayLogicalPath>> {
    let directory: &str = Ltx::directory_of(path.as_str());
    let mut included: Vec<XrayLogicalPath> = Vec::new();

    for statement in source.read_included(path.as_str())? {
      for reached in source.resolve_include(directory, &statement)? {
        included.push(XrayLogicalPath::new(&reached)?);
      }
    }

    Ok(included)
  }
}
