use xrf_collections::{BTreeMap, BTreeSet, OrderedMap};

use crate::keyword::ltx_schema_keyword::LtxSchemaKeyword;
use crate::read::source::ltx_schema_inherited_line::LtxSchemaInheritedLine;
use crate::read::source::ltx_schema_section::LtxSchemaSection;

/// Lines of a schema's fields by name, those of its parents among them.
pub(crate) type LtxSchemaLines<'a> = OrderedMap<&'a str, LtxSchemaInheritedLine<'a>>;

/// Lines that schemas take from their parents.
pub(crate) struct LtxSchemaInheritance<'a> {
  sections: &'a BTreeMap<String, LtxSchemaSection>,
  /// Lines of the schemas asked for so far, and of their parents.
  collected: BTreeMap<&'a str, LtxSchemaLines<'a>>,
}

impl<'a> LtxSchemaInheritance<'a> {
  pub(crate) fn new(sections: &'a BTreeMap<String, LtxSchemaSection>) -> Self {
    Self {
      sections,
      collected: BTreeMap::new(),
    }
  }

  /// Returns the lines of the fields of `section`: a later parent's in place of an earlier one's, and its own in place
  /// of either. A schema that inherits itself takes none from its parents.
  pub(crate) fn collect(&mut self, section: &'a LtxSchemaSection) -> LtxSchemaLines<'a> {
    if let Some(lines) = self.collected.get(&*section.name) {
      return lines.clone();
    }

    let mut lines: LtxSchemaLines<'a> = LtxSchemaLines::default();

    if !self.is_loop(section) {
      let sections: &'a BTreeMap<String, LtxSchemaSection> = self.sections;

      for parent in section.parents.iter().filter_map(|parent| sections.get(parent)) {
        Self::replace(&mut lines, self.collect(parent));
      }
    }

    let own: LtxSchemaLines<'a> = section
      .lines
      .iter()
      .filter(|line| !line.is_of_schema())
      .map(|line| {
        (
          line.name.as_str(),
          LtxSchemaInheritedLine {
            line,
            is_outdated: false,
          },
        )
      })
      .collect();

    Self::replace(&mut lines, own);
    self.collected.insert(&section.name, lines.clone());

    lines
  }

  /// Puts `added` in place of the `lines` of the same names, and marks those below a field that is written anew.
  fn replace(lines: &mut LtxSchemaLines<'a>, added: LtxSchemaLines<'a>) {
    let replaced: BTreeSet<&str> = added
      .iter()
      .filter(|(_, new)| new.line.split_name().1.is_none())
      .filter(|(name, new)| lines.get(*name).is_some_and(|old| old.line.schema != new.line.schema))
      .map(|(name, _)| *name)
      .collect();

    for inherited in lines.values_mut() {
      if let (field, Some(_)) = inherited.line.split_name() {
        inherited.is_outdated |= replaced.contains(field);
      }
    }

    lines.extend(added);
  }

  /// Returns the reason a parent of `section` is unknown.
  pub(crate) fn find_unknown_parent(&self, section: &LtxSchemaSection) -> Option<String> {
    let unknown: &String = section
      .parents
      .iter()
      .find(|parent| !self.sections.contains_key(*parent))?;

    Some(LtxSchemaKeyword::describe_unknown(
      "schema of these files",
      unknown,
      self.sections.keys().map(String::as_str),
    ))
  }

  /// Returns whether `section` is among its own parents, near or far.
  pub(crate) fn is_loop(&self, section: &LtxSchemaSection) -> bool {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut open: Vec<&str> = section.parents.iter().map(String::as_str).collect();

    while let Some(name) = open.pop() {
      if *name == *section.name {
        return true;
      }

      if seen.insert(name)
        && let Some(parent) = self.sections.get(name)
      {
        open.extend(parent.parents.iter().map(String::as_str));
      }
    }

    false
  }
}
