use std::borrow::Cow;

use xrf_collections::{BTreeMap, BTreeSet, HashMap};
use xrf_ltx::fold_section_name;

use crate::file::config_file::ConfigFile;

/// Config sections that definitions are named after.
///
/// A section's name may contain dots, and a definition's name has an underscore for each.
#[derive(Clone, Debug, Default)]
pub struct SectionNames {
  /// Sections for each definition name that matches one with a dot, the ones with a dot first.
  dotted: HashMap<String, Vec<String>>,
}

impl SectionNames {
  /// Reads the section names of `system`, a tree's resolved `system.ltx`. Without it, every name is that of its
  /// section.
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

  /// Returns the name of the definition for `section`, in lower case however a config spells it.
  pub fn get_name(section: &str) -> Cow<'_, str> {
    let section: Cow<'_, str> = fold_section_name(section);

    if section.contains('.') {
      Cow::Owned(section.replace('.', "_"))
    } else {
      section
    }
  }

  /// Returns the section that definition `name` is for, the first of several.
  pub fn get_section<'a>(&'a self, name: &'a str) -> &'a str {
    self
      .dotted
      .get(name)
      .and_then(|sections| sections.first())
      .map_or(name, String::as_str)
  }

  /// Returns `definitions`, given by name, under every section each is for.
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
