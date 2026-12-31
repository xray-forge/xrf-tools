use xrf_collections::{BTreeMap, BTreeSet};
use xrf_ltx::LtxValue;

use crate::issue::definition_issue::DefinitionIssue;
use crate::issue::definition_issues::DefinitionIssues;
use crate::issue::definition_location::DefinitionLocation;
use crate::names::definition_key::DefinitionKey;
use crate::tree::definition_entry_child::DefinitionEntryChild;
use crate::tree::definition_entry_field::DefinitionEntryField;
use crate::tree::definition_entry_part::DefinitionEntryPart;

/// Definition with every layer merged, its fields by their whole paths.
#[derive(Clone, Debug)]
pub struct DefinitionEntry {
  /// Index in the load order of the layer that declares the definition.
  pub(crate) layer: usize,
  /// Location of the header that declares the definition.
  pub(crate) location: DefinitionLocation,
  pub(crate) fields: BTreeMap<String, DefinitionEntryField>,
  /// Parts that hold a field, by their whole paths.
  parts: BTreeMap<String, DefinitionEntryPart>,
  /// Line of the patch that last took each field away, by its whole path.
  unset: BTreeMap<String, DefinitionLocation>,
  /// Number of parts written so far, those cleared since too.
  written: usize,
}

impl DefinitionEntry {
  /// Creates the definition that `layer` declares at `location`, with no field yet.
  pub(crate) fn new(layer: usize, location: DefinitionLocation) -> Self {
    Self {
      layer,
      location,
      fields: BTreeMap::new(),
      parts: BTreeMap::new(),
      unset: BTreeMap::new(),
      written: 0,
    }
  }

  /// Creates a definition of `fields`, each a path and its value, all written at `location`.
  pub fn of_fields(location: &DefinitionLocation, fields: impl IntoIterator<Item = (String, LtxValue)>) -> Self {
    let mut entry: Self = Self::new(0, location.clone());

    for (path, value) in fields {
      entry.set(
        0,
        path,
        DefinitionEntryField {
          value,
          location: location.clone(),
        },
      );
    }

    entry
  }

  /// Returns the line of the header that declares the definition.
  pub fn get_location(&self) -> &DefinitionLocation {
    &self.location
  }

  /// Returns the field at `path`, none for a part.
  pub fn get_field(&self, path: &str) -> Option<&DefinitionEntryField> {
    self.fields.get(path)
  }

  /// Returns every field by its whole path, in the order of the paths.
  pub fn list_fields(&self) -> impl Iterator<Item = (&str, &DefinitionEntryField)> {
    self.fields.iter().map(|(path, field)| (path.as_str(), field))
  }

  /// Returns the whole paths of the parts that hold a field.
  pub fn list_parts(&self) -> impl Iterator<Item = &str> {
    self.parts.keys().map(String::as_str)
  }

  /// Sets the field at `path`, as `layer` writes it. A part it is the first field of takes the next place.
  pub(crate) fn set(&mut self, layer: usize, path: String, field: DefinitionEntryField) {
    for (dot, _) in path.match_indices('.') {
      if !self.parts.contains_key(&path[..dot]) {
        self.parts.insert(
          String::from(&path[..dot]),
          DefinitionEntryPart {
            layer,
            place: self.written,
            location: field.location.clone(),
          },
        );
        self.written += 1;
      }
    }

    self.fields.insert(path, field);
  }

  /// Returns the text of the field at `path` without its quotes, or `None` when it has none or holds a list or a record.
  pub fn get_text(&self, path: &str) -> Option<&str> {
    match &self.get_field(path)?.value {
      LtxValue::Text(text) => LtxValue::unquote_text(text).ok(),
      LtxValue::List(_) | LtxValue::Record(_) => None,
    }
  }

  /// Returns the texts of the list at `path` without their quotes, none when nothing is written there. An item that is no
  /// text is left out.
  pub fn list_texts(&self, path: &str) -> Vec<String> {
    let Some(items) = self.get_field(path).and_then(|it| it.value.to_items().ok()) else {
      return Vec::new();
    };

    items
      .iter()
      .filter_map(|it| match it {
        LtxValue::Text(text) => LtxValue::unquote_text(text).ok().map(String::from),
        LtxValue::List(_) | LtxValue::Record(_) => None,
      })
      .collect()
  }

  /// Returns the fields under `path`, each with the rest of its path: `rate` for `fire.rate` under `fire`.
  pub fn list_under<'a>(&'a self, path: &str) -> impl Iterator<Item = (&'a str, &'a DefinitionEntryField)> {
    let prefix: String = format!("{path}.");

    self
      .fields
      .range(prefix.clone()..)
      .map_while(move |(path, field)| Some((path.strip_prefix(&prefix)?, field)))
  }

  /// Returns what stands directly in the part at `path`, by name; an empty `path` is the definition itself.
  pub(crate) fn list_children(&self, path: &str) -> BTreeMap<&str, DefinitionEntryChild<'_>> {
    let mut children: BTreeMap<&str, DefinitionEntryChild<'_>> = BTreeMap::new();
    let mut add = |path, field| match str::split_once(path, '.') {
      Some((name, _)) => children.entry(name).or_default().is_part = true,
      None => children.entry(path).or_default().field = Some(field),
    };

    if path.is_empty() {
      self.list_fields().for_each(|(path, field)| add(path, field));
    } else {
      self.list_under(path).for_each(|(rest, field)| add(rest, field));
    }

    children
  }

  /// Returns whether anything is written at `path` or under it.
  pub fn holds(&self, path: &str) -> bool {
    self.fields.contains_key(path) || self.list_under(path).next().is_some()
  }

  /// Returns the numbers of the records in the list at `path`, in order.
  pub fn list_numbers(&self, path: &str) -> BTreeSet<u32> {
    self
      .list_under(path)
      .filter_map(|(rest, _)| Self::parse_number(rest.split('.').next()?))
      .collect()
  }

  /// Returns the names of the parts in the map at `path`, in the order first written: those of a later layer come
  /// after, and one that a patch changes keeps its place.
  pub fn list_names(&self, path: &str) -> Vec<&str> {
    let names: BTreeSet<&str> = self
      .list_under(path)
      .filter_map(|(rest, _)| rest.split('.').next())
      .filter(|name| !Self::is_numbered(name))
      .collect();
    let mut names: Vec<&str> = names.into_iter().collect();

    // A name with a value of its own is no part, and is refused as one.
    names.sort_by_key(|name| self.parts.get(&format!("{path}.{name}")).map(|part| part.place));

    names
  }

  /// Returns the outermost record around the field at `path` that a layer other than `layer` added to a list it did not
  /// make, with its path. A number is no name, so `layer` may have meant a record of its own.
  pub(crate) fn find_foreign_record<'p>(&self, layer: usize, path: &'p str) -> Option<(&'p str, &DefinitionEntryPart)> {
    path.match_indices('.').find_map(|(dot, _)| {
      let record: &str = &path[..dot];
      let (list, number) = record.rsplit_once('.')?;
      let part: &DefinitionEntryPart = self.parts.get(record)?;
      // Whoever wrote the part that holds the list numbers its records.
      let owner: usize = list
        .rsplit_once('.')
        .and_then(|(holder, _)| self.parts.get(holder))
        .map_or(self.layer, |holder| holder.layer);

      (Self::is_numbered(number) && part.layer != owner && part.layer != layer).then_some((record, part))
    })
  }

  /// Returns the line to report for an issue with `path`: the first field written at or under it, else the header.
  pub fn locate(&self, path: &str) -> &DefinitionLocation {
    self
      .fields
      .get(path)
      .into_iter()
      .chain(self.list_under(path).map(|(_, field)| field))
      .map(|field| &field.location)
      .min()
      .unwrap_or(&self.location)
  }

  /// Removes the field at `path` and everything under it, as the line at `location` asks, with each part that is left
  /// empty. Returns whether anything was removed.
  pub(crate) fn unset(&mut self, path: &str, location: &DefinitionLocation) -> bool {
    let is_removed: bool = self.clear(path, location);
    let mut part: Option<&str> = Some(path);

    while let Some(emptied) = part.filter(|part| self.list_under(part).next().is_none()) {
      self.parts.remove(emptied);
      part = emptied.rsplit_once('.').map(|(holder, _)| holder);
    }

    is_removed
  }

  /// Removes the field at `path` and everything under it, as the line at `location` asks, but keeps the place of a part
  /// there. Returns whether anything was removed.
  pub(crate) fn clear(&mut self, path: &str, location: &DefinitionLocation) -> bool {
    let prefix: String = format!("{path}.");
    let removed: Vec<String> = self
      .fields
      .extract_if(.., |written, _| written == path || written.starts_with(&prefix))
      .map(|(written, _)| written)
      .collect();
    let is_removed: bool = !removed.is_empty();

    self
      .unset
      .extend(removed.into_iter().map(|written| (written, location.clone())));
    self.parts.retain(|written, _| !written.starts_with(&prefix));

    is_removed
  }

  /// Returns the line of the patch that took the field at `path` away, or a field under it; `None` when none did.
  pub fn find_unset(&self, path: &str) -> Option<&DefinitionLocation> {
    let prefix: String = format!("{path}.");

    self.unset.get(path).or_else(|| {
      self
        .unset
        .range(prefix.clone()..)
        .next()
        .filter(|(written, _)| written.starts_with(&prefix))
        .map(|(_, location)| location)
    })
  }

  /// Checks that every numbered list of this definition, `key`, counts from 1 with no gap.
  ///
  /// A gap usually comes from a record that a patch removed. A record named by a word is left for the kind's schema to
  /// report.
  pub(crate) fn check_lists(&self, key: &DefinitionKey) -> DefinitionIssues {
    let mut issues: DefinitionIssues = DefinitionIssues::default();

    for list in self.find_lists() {
      let mut names: BTreeMap<&str, &DefinitionLocation> = BTreeMap::new();

      for (rest, field) in self.list_under(list) {
        names
          .entry(rest.split('.').next().unwrap_or_default())
          .and_modify(|location| *location = (*location).min(&field.location))
          .or_insert(&field.location);
      }

      let mut numbers: BTreeMap<u32, &DefinitionLocation> = BTreeMap::new();

      for (name, location) in names {
        match Self::parse_number(name) {
          Some(number) => {
            numbers.insert(number, location);
          }
          None if Self::is_numbered(name) => issues.push(DefinitionIssue::of_field(
            location,
            key,
            &format!("{list}.{name}"),
            format!("'{name}' is no number of a list: write 1, 2, 3"),
          )),
          None => {}
        }
      }

      if let Some((expected, (number, location))) = (1_u32..)
        .zip(&numbers)
        .find(|(expected, (number, _))| expected != *number)
      {
        let unset: Option<&DefinitionLocation> = self.find_unset(&format!("{list}.{expected}"));
        let cause: &str = if unset.is_some() {
          ", as this line takes it away"
        } else {
          ""
        };

        issues.push(DefinitionIssue::of_field(
          unset.unwrap_or(location),
          key,
          &format!("{list}.{number}"),
          format!("the list has no {expected}{cause}: number its records from 1 with no gap"),
        ));
      }
    }

    issues
  }

  /// Returns whether `name` is only digits, as a record's name must be.
  pub fn is_numbered(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|it| it.is_ascii_digit())
  }

  /// Parses `name` as a record's number, accepting `1` but not `01`.
  fn parse_number(name: &str) -> Option<u32> {
    name.parse().ok().filter(|number: &u32| number.to_string() == name)
  }

  /// Returns the paths that have a child named by digits.
  fn find_lists(&self) -> BTreeSet<&str> {
    let mut lists: BTreeSet<&str> = BTreeSet::new();

    for path in self.fields.keys() {
      for (dot, _) in path.match_indices('.') {
        let child: &str = path[dot + 1..].split('.').next().unwrap_or_default();

        if Self::is_numbered(child) {
          lists.insert(&path[..dot]);
        }
      }
    }

    lists
  }
}
