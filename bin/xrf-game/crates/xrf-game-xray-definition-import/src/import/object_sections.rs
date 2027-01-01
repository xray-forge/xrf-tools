use xray_spawn::{AlifeClass, ClsId};
use xrf_collections::BTreeMap;
use xrf_game_config::SectionNames;

use crate::import::config_reader::ConfigReader;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::object_section::ObjectSection;
use crate::import::unique_name::UniqueName;

/// Sections of `system.ltx` that define one sort of object, in the config's order.
#[derive(Clone, Debug)]
pub(crate) struct ObjectSections<'a> {
  sections: Vec<ObjectSection<'a>>,
  /// Index of each section by its definition name.
  indexes: BTreeMap<String, usize>,
}

impl<'a> ObjectSections<'a> {
  /// Reads the sections whose class satisfies `is_kind`. Of two with the same definition name, the first is kept and
  /// the other noted.
  pub(crate) fn read(
    config: &'a ConfigReader<'a>,
    is_kind: impl Fn(&AlifeClass) -> bool,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> Self {
    let mut sections: Vec<ObjectSection<'a>> = Vec::new();
    let mut indexes: BTreeMap<String, usize> = BTreeMap::new();

    for (name, section) in config.get_system() {
      let Some(class) = section
        .get("class")
        .and_then(|class| ClsId::from_class_name(class.trim()))
      else {
        continue;
      };
      let alife_class: AlifeClass = AlifeClass::from_cls_id(&class);

      if !is_kind(&alife_class) {
        continue;
      }

      let definition_name: String = SectionNames::get_name(name).into_owned();

      if let Some(first) = indexes.get(&definition_name) {
        let first: &str = sections[*first].name;

        notes.push(DefinitionImportNote::of_section(
          name,
          &format!("takes the same name as [{first}], so it is defined as that one"),
        ));

        continue;
      }

      let Some(section) = config.find(name) else {
        continue;
      };

      // Its class is read above, before the section is opened.
      section.skip(&["class"]);
      indexes.insert(definition_name.clone(), sections.len());
      sections.push(ObjectSection {
        name,
        definition_name,
        section,
        class,
        alife_class,
      });
    }

    Self { sections, indexes }
  }

  pub(crate) fn iter(&self) -> impl Iterator<Item = &ObjectSection<'a>> {
    self.sections.iter()
  }

  /// Returns a name for a definition of no section: `base`, with a number after it when a section has that name.
  pub(crate) fn find_unique_name(&self, base: &str) -> String {
    UniqueName::find(base, |name| self.find(name).is_none())
  }

  /// Returns the section that defines objects of section `name`.
  pub(crate) fn find(&self, name: &str) -> Option<&ObjectSection<'a>> {
    self
      .indexes
      .get(&*SectionNames::get_name(name))
      .map(|index| &self.sections[*index])
  }
}
