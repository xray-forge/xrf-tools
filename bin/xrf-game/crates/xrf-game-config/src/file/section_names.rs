use std::borrow::Cow;

use xrf_collections::{BTreeMap, BTreeSet, HashMap};

use crate::file::config_file::ConfigFile;

/// The config sections definitions are named for. Objects are made by section, whose name may hold a dot; a
/// definition's name holds none, so it stands there as an underscore.
#[derive(Clone, Debug, Default)]
pub struct SectionNames {
  /// The sections of each name that stands for one with a dot, those with a dot first.
  dotted: HashMap<String, Vec<String>>,
}

impl SectionNames {
  /// The sections of `system`, a tree's resolved `system.ltx`; without it, every name is its own section's.
  pub fn of_system(system: Option<&ConfigFile>) -> Self {
    let mut dotted: HashMap<String, Vec<String>> = HashMap::new();
    let Some(system) = system else {
      return Self::default();
    };

    for section in system.get_section_names().filter(|section| section.contains('.')) {
      dotted
        .entry(Self::get_name(section).into_owned())
        .or_default()
        .push(String::from(section));
    }

    for (name, sections) in &mut dotted {
      if system.has_section(name) {
        sections.push(name.clone());
      }
    }

    Self { dotted }
  }

  /// Returns the name `section` is defined by.
  pub fn get_name(section: &str) -> Cow<'_, str> {
    if section.contains('.') {
      Cow::Owned(section.replace('.', "_"))
    } else {
      Cow::Borrowed(section)
    }
  }

  /// Returns the section definition `name` is for, the first of several.
  pub fn get_section<'a>(&'a self, name: &'a str) -> &'a str {
    self
      .dotted
      .get(name)
      .and_then(|sections| sections.first())
      .map_or(name, String::as_str)
  }

  /// Puts each of `definitions`, by name, under every section it is for.
  pub fn key_by_section<T: Clone>(&self, definitions: BTreeMap<String, T>) -> BTreeMap<String, T> {
    let mut keyed: BTreeMap<String, T> = BTreeMap::new();
    let mut taken: BTreeSet<&str> = BTreeSet::new();

    for (name, sections) in &self.dotted {
      if let Some(definition) = definitions.get(name) {
        keyed.extend(sections.iter().map(|section| (section.clone(), definition.clone())));
        taken.insert(name);
      }
    }

    keyed.extend(
      definitions
        .into_iter()
        .filter(|(name, _)| !taken.contains(name.as_str())),
    );

    keyed
  }
}
