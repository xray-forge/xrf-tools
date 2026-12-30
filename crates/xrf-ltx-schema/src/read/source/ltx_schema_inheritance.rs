use xrf_collections::{BTreeMap, BTreeSet, OrderedMap};

use crate::keyword::ltx_schema_keyword::LtxSchemaKeyword;
use crate::read::source::ltx_schema_inherited_line::LtxSchemaInheritedLine;
use crate::read::source::ltx_schema_section::LtxSchemaSection;

/// Lines of a schema's fields by name, those of its parents among them.
pub(crate) type LtxSchemaLines<'a> = OrderedMap<&'a str, LtxSchemaInheritedLine<'a>>;

/// Lines that schemas take from their parents.
pub(crate) struct LtxSchemaInheritance<'a> {
  sections: &'a BTreeMap<String, LtxSchemaSection>,
  /// Lines of each schema by its name.
  lines: BTreeMap<&'a str, LtxSchemaLines<'a>>,
  /// Names of the schemas that inherit themselves.
  loops: BTreeSet<&'a str>,
}

impl<'a> LtxSchemaInheritance<'a> {
  /// Collects the lines of the fields of each of `sections`: a later parent's in place of an earlier one's, and its own
  /// in place of either. A schema that inherits itself takes none from its parents.
  pub(crate) fn new(sections: &'a BTreeMap<String, LtxSchemaSection>) -> Self {
    let mut inheritance: Self = Self {
      sections,
      lines: BTreeMap::new(),
      loops: BTreeSet::new(),
    };
    let mut children: BTreeMap<&str, Vec<&LtxSchemaSection>> = BTreeMap::new();
    // Parents of each schema that are not collected yet.
    let mut waiting: BTreeMap<&str, usize> = BTreeMap::new();

    for section in sections.values() {
      let parents = section.parents.iter().filter(|parent| sections.contains_key(*parent));

      waiting.insert(&section.name, parents.clone().count());

      for parent in parents {
        children.entry(parent).or_default().push(section);
      }
    }

    // Parents go before their children, so no depth of inheritance is walked twice.
    let mut open: Vec<&LtxSchemaSection> = sections
      .values()
      .filter(|section| waiting.get(&*section.name) == Some(&0))
      .collect();

    inheritance.collect(&mut open, &children, &mut waiting);

    // What still waits inherits itself, or a schema that does.
    inheritance.loops = sections
      .values()
      .filter(|section| !inheritance.lines.contains_key(&*section.name))
      .filter(|section| Self::is_own_parent(sections, section))
      .map(|section| &*section.name)
      .collect();
    open.extend(inheritance.loops.iter().filter_map(|name| sections.get(*name)));
    inheritance.collect(&mut open, &children, &mut waiting);

    inheritance
  }

  /// Returns the lines of the fields of `section`, one of the sections collected.
  pub(crate) fn get_lines(&self, section: &LtxSchemaSection) -> &LtxSchemaLines<'a> {
    &self.lines[&*section.name]
  }

  /// Returns whether `section` is among its own parents, near or far.
  pub(crate) fn is_loop(&self, section: &LtxSchemaSection) -> bool {
    self.loops.contains(&*section.name)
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

  /// Collects the lines of the `open` schemas, and of each of their `children` once none of its parents is `waiting`.
  fn collect(
    &mut self,
    open: &mut Vec<&'a LtxSchemaSection>,
    children: &BTreeMap<&str, Vec<&'a LtxSchemaSection>>,
    waiting: &mut BTreeMap<&str, usize>,
  ) {
    while let Some(section) = open.pop() {
      let lines: LtxSchemaLines<'a> = self.join_lines(section);

      self.lines.insert(&section.name, lines);

      for child in children.get(&*section.name).into_iter().flatten() {
        if let Some(count) = waiting.get_mut(&*child.name) {
          *count = count.saturating_sub(1);

          // A schema of a loop is open already.
          if *count == 0 && !self.loops.contains(&*child.name) {
            open.push(child);
          }
        }
      }
    }
  }

  /// Returns the lines of `section` and of its parents, whose own are collected.
  fn join_lines(&self, section: &'a LtxSchemaSection) -> LtxSchemaLines<'a> {
    let mut lines: LtxSchemaLines<'a> = LtxSchemaLines::default();

    if !self.is_loop(section) {
      for parent in &section.parents {
        if let Some(inherited) = self.lines.get(parent.as_str()) {
          Self::replace(&mut lines, inherited.iter().map(|(name, line)| (*name, *line)));
        }
      }
    }

    let own = section.lines.iter().filter(|line| !line.is_of_schema()).map(|line| {
      (
        line.name.as_str(),
        LtxSchemaInheritedLine {
          line,
          is_outdated: false,
        },
      )
    });

    Self::replace(&mut lines, own);

    lines
  }

  /// Puts `added` in place of the `lines` of the same names, and marks those below a field that is written anew.
  fn replace(
    lines: &mut LtxSchemaLines<'a>,
    added: impl Iterator<Item = (&'a str, LtxSchemaInheritedLine<'a>)> + Clone,
  ) {
    let replaced: BTreeSet<&str> = added
      .clone()
      .filter(|(_, new)| new.line.split_name().1.is_none())
      .filter(|(name, new)| lines.get(*name).is_some_and(|old| old.line.schema != new.line.schema))
      .map(|(name, _)| name)
      .collect();

    for inherited in lines.values_mut() {
      if let (field, Some(_)) = inherited.line.split_name() {
        inherited.is_outdated |= replaced.contains(field);
      }
    }

    for (name, line) in added {
      // The later of two patterns wins, so one written anew takes the last place.
      if name.starts_with('"') {
        lines.shift_remove(name);
      }

      lines.insert(name, line);
    }
  }

  /// Returns whether `section` is reached from its own parents.
  fn is_own_parent(sections: &BTreeMap<String, LtxSchemaSection>, section: &LtxSchemaSection) -> bool {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut open: Vec<&str> = section.parents.iter().map(String::as_str).collect();

    while let Some(name) = open.pop() {
      if *name == *section.name {
        return true;
      }

      if seen.insert(name)
        && let Some(parent) = sections.get(name)
      {
        open.extend(parent.parents.iter().map(String::as_str));
      }
    }

    false
  }
}
