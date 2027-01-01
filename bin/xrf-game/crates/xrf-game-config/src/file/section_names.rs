use xrf_collections::HashMap;
use xrf_definition::DefinitionKey;

use crate::file::config_file::ConfigFile;

/// Config sections that definitions are named after.
///
/// A section's name may contain dots and other characters that a definition's name cannot. The definition's name has an
/// underscore for each.
#[derive(Clone, Debug, Default)]
pub struct SectionNames {
  /// Sections for each definition name that some section spells otherwise, those spelled otherwise first.
  respelled: HashMap<String, Vec<String>>,
}

impl SectionNames {
  /// Reads the section names of `system`, a tree's resolved `system.ltx`. Without it, every name is that of its
  /// section.
  pub fn of_system(system: Option<&ConfigFile>) -> Self {
    let mut respelled: HashMap<String, Vec<String>> = HashMap::new();
    let Some(system) = system else {
      return Self::default();
    };

    for section in system.get_section_names() {
      let name: String = Self::get_name(section);

      if name != section {
        respelled.entry(name).or_default().push(String::from(section));
      }
    }

    for (name, sections) in &mut respelled {
      if system.has_section(name) {
        sections.push(name.clone());
      }
    }

    Self { respelled }
  }

  /// Returns the name of the definition for `section`, in lower case however a config spells it.
  pub fn get_name(section: &str) -> String {
    DefinitionKey::clean_name(section)
  }

  /// Returns the section that definition `name` is for, the first of several.
  pub fn get_section<'a>(&'a self, name: &'a str) -> &'a str {
    self
      .respelled
      .get(name)
      .and_then(|sections| sections.first())
      .map_or(name, String::as_str)
  }
}
