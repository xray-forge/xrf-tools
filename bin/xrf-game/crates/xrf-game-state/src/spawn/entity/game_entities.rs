use serde::Serialize;
use xray_spawn::{AlifeClass, ClsId};
use xrf_collections::{BTreeMap, HashSet};
use xrf_game_alife::AlifePart;
use xrf_game_config::{
  ConfigFile, ConfigIssue, ConfigIssues, ConfigSource, SectionDefinitionCheck, SectionNames, Severity,
};
use xrf_game_contract::EntityReferences;
use xrf_game_definition::{DefinitionKind, DefinitionLoader, DefinitionReference};
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry, ObjectSwitching};

use crate::spawn::entity::entity_definition::EntityDefinition;

/// Entities of a tree's definitions, by name, with those that systems look up.
#[derive(Clone, Debug, Default, Serialize)]
pub struct GameEntities {
  entities: BTreeMap<EntityName, EntityDefinition>,
  /// Name in its header of each entity read, which may have dots.
  #[serde(skip)]
  headers: BTreeMap<EntityName, String>,
  /// Solid props.
  #[serde(skip)]
  solids: HashSet<EntityName>,
  #[serde(skip)]
  smart_terrains: HashSet<EntityName>,
  /// Config sections that entities are named after.
  #[serde(skip)]
  sections: SectionNames,
}

impl GameEntities {
  /// Creates a table of `entities` by name.
  pub fn new(entities: impl IntoIterator<Item = (EntityName, EntityDefinition)>) -> Self {
    let entities: BTreeMap<EntityName, EntityDefinition> = entities.into_iter().collect();
    let list_names = |is_listed: fn(&EntityDefinition) -> bool| -> HashSet<EntityName> {
      entities
        .iter()
        .filter(|(_, entity)| is_listed(entity))
        .map(|(name, _)| name.clone())
        .collect()
    };

    Self {
      solids: list_names(|entity| entity.is_solid),
      smart_terrains: list_names(|entity| entity.is_smart_terrain),
      entities,
      headers: BTreeMap::default(),
      sections: SectionNames::default(),
    }
  }

  /// Reads every entity of `loader`, named after `sections`.
  ///
  /// It is a failure for two to have one name, as `[entity.a.b]` and `[entity.a_b]` do. One with a loadout but no
  /// inventory gets a warning.
  pub(crate) fn read(loader: &mut DefinitionLoader, sections: SectionNames) -> Self {
    let entities: BTreeMap<String, EntityDefinition> = loader.read();
    let mut headers: BTreeMap<EntityName, String> = BTreeMap::new();

    for (name, entity) in &entities {
      if entity.inventory.is_none() && entity.loadout.is_some() {
        loader.push_warning::<EntityDefinition>(name, "names a loadout and no inventory, so it starts with nothing");
      }

      if let Some(other) = headers.insert(EntityName::new(name), name.clone()) {
        loader.push_definition_failure::<EntityDefinition>(
          name,
          format!("is the same entity as [entity.{other}], since a dot in its name counts as '_'"),
        );
      }
    }

    Self {
      headers,
      sections,
      ..Self::new(
        entities
          .into_iter()
          .map(|(name, entity)| (EntityName::new(&name), entity)),
      )
    }
  }

  pub fn get(&self, name: &EntityName) -> Option<&EntityDefinition> {
    self.entities.get(name)
  }

  /// Adds a warning of the entity `name` to `loader`, which read it.
  pub(crate) fn push_warning(&self, loader: &mut DefinitionLoader, name: &EntityName, message: &str) {
    if let Some(header) = self.headers.get(name) {
      loader.push_warning::<EntityDefinition>(header, message);
    }
  }

  /// Returns the config section of `name`, for what `system.ltx` alone still says of its objects.
  pub fn get_section<'a>(&'a self, name: &'a EntityName) -> &'a str {
    self.sections.get_section(name.as_str())
  }

  /// Returns the config section of the entity of object `id`; an empty one for an object without a record.
  pub(crate) fn get_object_section<'a>(&'a self, objects: &'a ObjectRegistry, id: ObjectId) -> &'a str {
    objects.get_entity(id).map_or("", |entity| self.get_section(entity))
  }

  pub(crate) const fn get_sections(&self) -> &SectionNames {
    &self.sections
  }

  /// Returns every entity by name, in the order of the names.
  pub fn iter(&self) -> impl Iterator<Item = (&EntityName, &EntityDefinition)> {
    self.entities.iter()
  }

  /// Returns the definitions of one kind that the entities refer to, each by what `find` takes from its entity.
  pub(crate) fn list_references<K: DefinitionKind>(
    &self,
    find: impl Fn(&EntityDefinition) -> Option<&DefinitionReference<K>>,
  ) -> EntityReferences<K> {
    EntityReferences::new(
      self
        .entities
        .iter()
        .filter_map(|(name, entity)| Some((name.clone(), find(entity)?.clone()))),
    )
  }

  pub fn get_solids(&self) -> &HashSet<EntityName> {
    &self.solids
  }

  pub fn get_smart_terrains(&self) -> &HashSet<EntityName> {
    &self.smart_terrains
  }

  /// Gives object `id` the rows of its entity, with the `switching` its placement chooses, if any.
  pub(crate) fn fill(&self, objects: &mut ObjectRegistry, id: ObjectId, switching: Option<ObjectSwitching>) {
    if let Some(entity) = objects.get_entity(id).and_then(|name| self.get(name)) {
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

  /// Returns a warning at the first section of `system` that X-Ray makes an object of and that has no entity, at the
  /// first that it makes an item of and whose entity names none, and at the first such creature.
  ///
  /// A section of X-Ray's own trader class counts as a creature, since it is imported only once made a stalker.
  pub(crate) fn check_sections(&self, system: &ConfigFile) -> Vec<ConfigIssue> {
    let is_class = |class: &str, is_kind: fn(&AlifeClass) -> bool| -> bool {
      ClsId::from_class_name(class).is_some_and(|class| is_kind(&AlifeClass::from_cls_id(&class)))
    };
    // A section without an entity is told of once, by the first check.
    let is_whole = |section: &str, has_part: fn(&EntityDefinition) -> bool| -> bool {
      self.get(&EntityName::new(section)).is_none_or(has_part)
    };

    [
      SectionDefinitionCheck {
        kind: "entity",
        effect: "their objects do nothing",
      }
      .run(
        system,
        |class| is_class(class, |class| *class != AlifeClass::Unknown),
        |section| self.entities.contains_key(&EntityName::new(section)),
      ),
      SectionDefinitionCheck {
        kind: "item",
        effect: "nobody takes or uses them",
      }
      .run(
        system,
        |class| is_class(class, AlifeClass::is_inventory_item),
        |section| is_whole(section, |entity| entity.item.is_some()),
      ),
      SectionDefinitionCheck {
        kind: "creature",
        effect: "they neither move, attack nor take harm",
      }
      .run(
        system,
        |class| {
          is_class(class, |class| {
            class.is_creature() || *class == AlifeClass::CseAlifeTrader
          })
        },
        |section| is_whole(section, |entity| entity.creature.is_some()),
      ),
    ]
    .into_iter()
    .flatten()
    .collect()
  }

  /// Adds a warning to `issues` for each custom data file that does not read, naming the first entity it belongs to.
  pub(crate) fn check_custom_data(&self, configs: &dyn ConfigSource, issues: &mut ConfigIssues) {
    let mut checked: HashSet<&str> = HashSet::default();

    for (name, entity) in self.iter() {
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
          message: format!("is the custom data of [entity.{name}], and does not read: {error}"),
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
