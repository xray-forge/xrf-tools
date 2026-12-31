use xray_spawn::{AlifeClass, ClsId};
use xrf_collections::BTreeMap;
use xrf_game_config::SectionNames;
use xrf_ltx::Section;

use crate::entity::entity_file::EntityFile;
use crate::entity::entity_section::EntitySection;
use crate::import::config_reader::ConfigReader;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::weapon::launched_projectiles::LaunchedProjectiles;

/// Sections of `system.ltx` that give an entity, in the config's order.
#[derive(Clone, Debug)]
pub(crate) struct EntitySections<'a> {
  sections: Vec<EntitySection<'a>>,
  /// Index of each section by its definition name.
  indexes: BTreeMap<String, usize>,
}

impl<'a> EntitySections<'a> {
  /// Reads the sections of `config` whose class makes an object. Of two with the same definition name, the first is
  /// kept, and the other noted unless the imports of items and creatures do.
  pub(crate) fn read(config: &ConfigReader<'a>, notes: &mut Vec<DefinitionImportNote>) -> Self {
    let mut sections: Vec<EntitySection<'a>> = Vec::new();
    let mut indexes: BTreeMap<String, usize> = BTreeMap::new();

    // The sections are not opened, so keys of zones and props that nothing reads are not noted one by one.
    for (name, section) in config.get_system() {
      let Some(class) = Self::read_class(section) else {
        continue;
      };
      let definition_name: String = SectionNames::get_name(name).into_owned();

      if let Some(first) = indexes.get(&definition_name) {
        let file: EntityFile = EntityFile::of_class(&class);

        if file != EntityFile::of_class(&sections[*first].class)
          || !matches!(file, EntityFile::Creatures | EntityFile::Items)
        {
          notes.push(DefinitionImportNote::of_section(
            name,
            &format!(
              "takes the same name as [{}], so its objects are of that entity",
              sections[*first].name
            ),
          ));
        }

        continue;
      }

      indexes.insert(definition_name.clone(), sections.len());
      sections.push(EntitySection {
        name,
        definition_name,
        section,
        class,
      });
    }

    Self { sections, indexes }
  }

  pub(crate) fn iter(&self) -> impl Iterator<Item = &EntitySection<'a>> {
    self.sections.iter()
  }

  /// Returns the section that gives the entity of objects of section `name`.
  pub(crate) fn find(&self, name: &str) -> Option<&EntitySection<'a>> {
    self
      .indexes
      .get(&*SectionNames::get_name(name))
      .map(|index| &self.sections[*index])
  }

  /// Returns whether a section of `class` among these is a launcher's projectile. X-Ray creates it only as it is
  /// launched, so it alone is here without a class in A-Life.
  pub(crate) const fn is_projectile(class: &AlifeClass) -> bool {
    matches!(class, AlifeClass::Unknown)
  }

  /// Returns the class of `section`; `None` without one or for one that makes no object of the game.
  fn read_class(section: &Section) -> Option<AlifeClass> {
    let class_id: ClsId = ClsId::from_class_name(section.get("class")?.trim())?;
    let class: AlifeClass = AlifeClass::from_cls_id(&class_id);

    match class {
      AlifeClass::CseAlifeTrader => None,
      AlifeClass::Unknown => LaunchedProjectiles::is_projectile(&class_id).then_some(class),
      _ => Some(class),
    }
  }
}
