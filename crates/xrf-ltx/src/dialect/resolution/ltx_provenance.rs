use std::borrow::Cow;
use std::sync::Arc;

use xrf_collections::HashMap;

use crate::dialect::LtxFieldOrigin;
use crate::syntax::fold_section_name;

/// Origins of a resolved config's fields, grouped by section, which is found in any case as [`crate::Ltx::section`]
/// finds it.
///
/// Root fields are the one inexact case: the root section merges across files, so when two files write root fields, all
/// of them report the first file merged.
#[derive(Debug, Default)]
pub struct LtxProvenance {
  sections: HashMap<Arc<str>, HashMap<Arc<str>, LtxFieldOrigin>>,
  /// Parents of every section that has any, in header order.
  parents: HashMap<Arc<str>, Vec<Arc<str>>>,
}

impl LtxProvenance {
  /// Returns whether nothing was recorded, as when the resolution was not asked for provenance.
  pub fn is_empty(&self) -> bool {
    self.sections.is_empty()
  }

  /// Returns whether the dialect ranks statements by load order, so every field is [`LtxFieldOrigin::Loaded`].
  pub fn is_ranked(&self) -> bool {
    self
      .sections
      .values()
      .find_map(|fields| fields.values().next())
      .is_some_and(|origin| matches!(origin, LtxFieldOrigin::Loaded { .. }))
  }

  /// Returns the number of recorded sections.
  pub fn len(&self) -> usize {
    self.sections.len()
  }

  /// Returns the origin of one field.
  pub fn get(&self, section: &str, key: &str) -> Option<&LtxFieldOrigin> {
    Self::find(&self.sections, section)?.get(key)
  }

  /// Iterates over the recorded fields of one section, in no particular order; empty for an unknown section.
  pub fn iter_section(&self, section: &str) -> impl Iterator<Item = (&str, &LtxFieldOrigin)> {
    Self::find(&self.sections, section)
      .into_iter()
      .flat_map(|fields| fields.iter().map(|(key, origin)| (&**key, origin)))
  }

  /// Returns the sections inheritance searches for `key` when `section` is read, down to the one that writes it, or all
  /// of them when none does.
  ///
  /// The order is the section itself, then its parents from the last named, each with its own. Setting the key in any
  /// of them changes `section` unless an earlier one has it. Under a dialect that records no parents, the list is the
  /// section alone.
  pub fn list_lineage<'a>(&'a self, section: &'a str, key: &str) -> Vec<&'a str> {
    let mut lineage: Vec<&str> = Vec::new();
    let mut open: Vec<&str> = vec![section];

    while let Some(section) = open.pop() {
      // Already searched through another parent, without finding the key.
      if lineage.contains(&section) {
        continue;
      }

      lineage.push(section);

      if self.get(section, key).is_some_and(|origin| !origin.is_inherited()) {
        break;
      }

      // The last parent is searched first, with its own, so it is taken off the end.
      open.extend(
        Self::find(&self.parents, section)
          .into_iter()
          .flatten()
          .map(|parent| &**parent),
      );
    }

    lineage
  }

  /// Iterates over the fields of a recorded section, with the origin each has in a section that inherits it.
  ///
  /// A field two levels up keeps the section that writes it.
  pub(crate) fn iter_inherited(&self, parent: &str) -> impl Iterator<Item = (Arc<str>, LtxFieldOrigin)> {
    self
      .sections
      .get_key_value(parent)
      .into_iter()
      .flat_map(|(parent, fields)| {
        fields.iter().map(|(key, origin)| {
          let origin: LtxFieldOrigin = match origin {
            LtxFieldOrigin::Declared { file } => LtxFieldOrigin::Inherited {
              section: Arc::clone(parent),
              file: file.clone(),
            },
            origin => origin.clone(),
          };

          (Arc::clone(key), origin)
        })
      })
  }

  /// Records the origin of one field, replacing any earlier one.
  pub fn insert(&mut self, section: Arc<str>, key: Arc<str>, origin: LtxFieldOrigin) {
    self.sections.entry(section).or_default().insert(key, origin);
  }

  /// Records the fields of a whole section.
  pub(crate) fn insert_section(&mut self, section: Arc<str>, fields: HashMap<Arc<str>, LtxFieldOrigin>) {
    self.sections.insert(section, fields);
  }

  /// Records the parents a section's header names.
  pub(crate) fn insert_parents(&mut self, section: Arc<str>, parents: Vec<Arc<str>>) {
    self.parents.insert(section, parents);
  }

  /// Returns the entry of `section`, under the name as given or its lowercase form.
  fn find<'m, T>(held: &'m HashMap<Arc<str>, T>, section: &str) -> Option<&'m T> {
    held.get(section).or_else(|| match fold_section_name(section) {
      Cow::Owned(folded) => held.get(&*folded),
      Cow::Borrowed(_) => None,
    })
  }

  /// Releases spare capacity.
  pub(crate) fn shrink_to_fit(&mut self) {
    self.sections.shrink_to_fit();
    self.parents.shrink_to_fit();

    for fields in self.sections.values_mut() {
      fields.shrink_to_fit();
    }
  }
}
