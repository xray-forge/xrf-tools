use serde::Serialize;
use xray_spawn::{AlifeClass, ClsId};
use xrf_collections::{BTreeMap, HashSet};
use xrf_game_alife::AlifePart;
use xrf_game_config::{
  ConfigFile, ConfigIssue, ConfigIssues, ConfigSource, SectionDefinitionCheck, SectionNames, Severity,
};
use xrf_game_definition::DefinitionLoader;
use xrf_game_objects::{ObjectId, ObjectRegistry, ObjectSwitching};

use crate::spawn::entity::entity_definition::EntityDefinition;

/// Entities of a tree's definitions, by section, with the sections that systems look up.
#[derive(Clone, Debug, Default, Serialize)]
pub struct GameEntities {
  entities: BTreeMap<String, EntityDefinition>,
  /// Sections of the solid props.
  #[serde(skip)]
  solids: HashSet<String>,
  /// Sections of the smart terrains.
  #[serde(skip)]
  smart_terrains: HashSet<String>,
}

impl GameEntities {
  /// Creates a table of `entities` by section.
  pub fn new(entities: impl IntoIterator<Item = (String, EntityDefinition)>) -> Self {
    let entities: BTreeMap<String, EntityDefinition> = entities.into_iter().collect();
    let list_sections = |is_listed: fn(&EntityDefinition) -> bool| -> HashSet<String> {
      entities
        .iter()
        .filter(|(_, entity)| is_listed(entity))
        .map(|(section, _)| section.clone())
        .collect()
    };

    Self {
      solids: list_sections(|entity| entity.is_solid),
      smart_terrains: list_sections(|entity| entity.is_smart_terrain),
      entities,
    }
  }

  /// Reads every entity of `loader`, keyed by its `sections`.
  pub(crate) fn read(loader: &mut DefinitionLoader, sections: &SectionNames) -> Self {
    Self::new(sections.key_by_section(loader.read()))
  }

  pub fn get(&self, section: &str) -> Option<&EntityDefinition> {
    self.entities.get(section)
  }

  /// Returns every entity by section, in the order of the sections.
  pub fn iter(&self) -> impl Iterator<Item = (&str, &EntityDefinition)> {
    self.entities.iter().map(|(section, entity)| (section.as_str(), entity))
  }

  pub fn get_solids(&self) -> &HashSet<String> {
    &self.solids
  }

  pub fn get_smart_terrains(&self) -> &HashSet<String> {
    &self.smart_terrains
  }

  /// Gives object `id` the rows of its entity, with the `switching` its placement chooses, if any.
  pub(crate) fn fill(&self, objects: &mut ObjectRegistry, id: ObjectId, switching: Option<ObjectSwitching>) {
    if let Some(entity) = self.get(objects.get_section(id)) {
      entity.alife.fill(objects, id, switching);
    } else if let Some(switching) = switching {
      objects.set_switching(id, switching);
    }
  }

  /// Gives the rows of their entities to those of the created objects `ids` that no placement put there.
  pub(crate) fn fill_made(&self, objects: &mut ObjectRegistry, ids: &[ObjectId]) {
    for id in ids {
      let is_made: bool = objects
        .get_records()
        .get(*id)
        .is_some_and(|record| record.placement.is_none());

      if is_made {
        self.fill(objects, *id, None);
      }
    }
  }

  /// Returns a warning at the first section of `system` that makes neither an item nor a creature and has no entity
  /// definition; `None` when all have one.
  pub(crate) fn check_sections(&self, system: &ConfigFile) -> Option<ConfigIssue> {
    SectionDefinitionCheck {
      kind: "entity",
      effect: "they stop nobody, run no smart terrain and leave with the player's distance",
    }
    .run(
      system,
      |class| {
        ClsId::from_class_name(class)
          .map(|class| AlifeClass::from_cls_id(&class))
          .is_some_and(|class| {
            !matches!(class, AlifeClass::Unknown | AlifeClass::CseAlifeTrader)
              && !class.is_inventory_item()
              && !class.is_creature()
          })
      },
      |section| self.entities.contains_key(section),
    )
  }

  /// Adds a warning to `issues` for each custom data file that does not read, naming the first entity it belongs to.
  pub(crate) fn check_custom_data(&self, configs: &dyn ConfigSource, issues: &mut ConfigIssues) {
    let mut checked: HashSet<&str> = HashSet::default();

    for (section, entity) in self.iter() {
      let Some(path) = entity.custom_data.as_deref() else {
        continue;
      };

      if checked.insert(path)
        && let Err(error) = configs.read_file(path)
      {
        issues.push(ConfigIssue {
          file: String::from(path),
          section: None,
          key: None,
          message: format!(
            "is the custom data of [entity.{}], and does not read: {error}",
            SectionNames::get_name(section)
          ),
          severity: Severity::Warning,
        });
      }
    }
  }

  /// Logs the number of entities and of each part.
  pub(crate) fn log(&self) {
    let count = |is_counted: fn(&EntityDefinition) -> bool| -> usize {
      self.entities.values().filter(|entity| is_counted(entity)).count()
    };

    log::info!(
      "Entities: {} defined, {} solid, {} smart terrains, {} treated by A-Life in their own way, {} with custom data, \
       {} with a story id",
      self.entities.len(),
      self.solids.len(),
      self.smart_terrains.len(),
      count(|entity| entity.alife != AlifePart::default()),
      count(|entity| entity.custom_data.is_some()),
      count(|entity| entity.story_id.is_some())
    );
  }
}
