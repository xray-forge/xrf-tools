use std::borrow::Cow;
use std::sync::Arc;

use xrf_collections::HashMap;

use crate::dialect::LtxFieldOrigin;
use crate::syntax::fold_section_name;

/// Where every resolved field came from, grouped by the section holding it.
///
/// Nested rather than keyed by a `(section, key)` pair, for two reasons. A pair key cannot be looked up from two
/// `&str` without building the owned halves first, so every read would allocate; and the question a caller actually
/// asks is "explain this section", which a flat map answers only by scanning. Both levels key on `Arc<str>`, which
/// borrows as `str`, so a lookup allocates nothing.
///
/// Storage is private: this is a record with a few questions, not a map that happens to hold origins. Each finds a
/// section however its name is cased, as [`crate::Ltx::section`] finds it.
///
/// One known limitation, pinned by `ltx::tests::field_provenance`: the root section is the only section that merges
/// across files instead of colliding, so when two files of one tree both write root fields, every root field reports
/// the first file merged. Every named section is exact, because `Ltx::merge_sections_from` refuses a duplicate of one.
#[derive(Debug, Default)]
pub struct LtxProvenance {
  sections: HashMap<Arc<str>, HashMap<Arc<str>, LtxFieldOrigin>>,
  /// The parents of every section that has any, in the order its header names them.
  parents: HashMap<Arc<str>, Vec<Arc<str>>>,
}

impl LtxProvenance {
  /// Whether nothing was recorded, which is the state of any resolution that was not asked for provenance.
  pub fn is_empty(&self) -> bool {
    self.sections.is_empty()
  }

  /// Whether the fields won a load-order contest ([`LtxFieldOrigin::Loaded`]), under a dialect that ranks statements.
  /// Such a dialect records every field so, patched or not, and any other none, so one answers for all.
  pub fn is_ranked(&self) -> bool {
    self
      .sections
      .values()
      .find_map(|fields| fields.values().next())
      .is_some_and(|origin| matches!(origin, LtxFieldOrigin::Loaded { .. }))
  }

  /// How many sections carry a record.
  pub fn len(&self) -> usize {
    self.sections.len()
  }

  /// Where one field came from.
  pub fn get(&self, section: &str, key: &str) -> Option<&LtxFieldOrigin> {
    Self::find(&self.sections, section)?.get(key)
  }

  /// Every recorded field of one section, in no particular order.
  ///
  /// Answers an empty iterator both for a section nothing recorded and for a section that does not exist, because a
  /// caller holding the resolved section already knows which it is looking at.
  pub fn iter_section(&self, section: &str) -> impl Iterator<Item = (&str, &LtxFieldOrigin)> {
    Self::find(&self.sections, section)
      .into_iter()
      .flat_map(|fields| fields.iter().map(|(key, origin)| (&**key, origin)))
  }

  /// The sections asked for `key` where `section` is read, in the order inheritance lets them answer: itself, then its
  /// parents from the last named, each with its own, down to the one that writes the key; every one of them where none
  /// does. So giving the key to any of them changes `section`, unless one before it has it.
  ///
  /// The section alone under a dialect that records no parents.
  pub fn list_lineage<'a>(&'a self, section: &'a str, key: &str) -> Vec<&'a str> {
    let mut lineage: Vec<&str> = Vec::new();

    self.extend_lineage(section, key, &mut lineage);

    lineage
  }

  /// Records where one field came from, replacing any earlier answer for it.
  ///
  /// Public for the same reason [`crate::Section::set_origin`] is: a dialect lives in another crate and has to fill in
  /// what it resolved. Reading stays through [`Self::get`] and [`Self::iter_section`].
  pub fn insert(&mut self, section: Arc<str>, key: Arc<str>, origin: LtxFieldOrigin) {
    self.sections.entry(section).or_default().insert(key, origin);
  }

  /// Records a whole section's fields at once, which is how a dialect fills this in.
  pub(crate) fn insert_section(&mut self, section: Arc<str>, fields: HashMap<Arc<str>, LtxFieldOrigin>) {
    self.sections.insert(section, fields);
  }

  /// Records the parents one section's header names.
  pub(crate) fn insert_parents(&mut self, section: Arc<str>, parents: Vec<Arc<str>>) {
    self.parents.insert(section, parents);
  }

  /// What `held` keeps for `section`: under the name as given, else under its lowercase form.
  fn find<'m, T>(held: &'m HashMap<Arc<str>, T>, section: &str) -> Option<&'m T> {
    held.get(section).or_else(|| match fold_section_name(section) {
      Cow::Owned(folded) => held.get(&*folded),
      Cow::Borrowed(_) => None,
    })
  }

  /// Adds `section` and those asked after it to `lineage`; answers whether one of them writes `key`.
  fn extend_lineage<'a>(&'a self, section: &'a str, key: &str, lineage: &mut Vec<&'a str>) -> bool {
    // Reached by another way already, and it had no answer then.
    if lineage.contains(&section) {
      return false;
    }

    lineage.push(section);

    self.get(section, key).is_some_and(|origin| !origin.is_inherited())
      || Self::find(&self.parents, section).is_some_and(|parents| {
        parents
          .iter()
          .rev()
          .any(|parent| self.extend_lineage(parent, key, lineage))
      })
  }

  /// Give back the growth room the record no longer needs.
  pub(crate) fn shrink_to_fit(&mut self) {
    self.sections.shrink_to_fit();
    self.parents.shrink_to_fit();

    for fields in self.sections.values_mut() {
      fields.shrink_to_fit();
    }
  }
}
