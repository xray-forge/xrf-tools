use xray_spawn::{AlifeClass, ClsId};
use xrf_game_config::{ConfigFile, ConfigIssue, ConfigIssues, Severity};
use xrf_game_objects::EntityName;
use xrf_game_state::{EntityDefinition, GameEntities};

use crate::creature::creature_type_import::CreatureTypeImport;

/// Check that a tree's definitions cover the sections of its X-Ray configs.
pub struct XraySectionCheck;

impl XraySectionCheck {
  /// Adds a warning to `issues` at the first section of `system` that X-Ray makes an object of and that has no entity
  /// in `entities`, at the first that it makes an item of and whose entity names none, and at the first such creature.
  ///
  /// A section of X-Ray's own trader class counts as a creature, though an import writes none until it is a stalker's.
  pub fn run(system: &ConfigFile, entities: &GameEntities, issues: &mut ConfigIssues) {
    let sections: Vec<(&str, AlifeClass, Option<&EntityDefinition>)> = system
      .get_ltx()
      .iter()
      .filter_map(|(name, section)| {
        let class: AlifeClass = AlifeClass::from_cls_id(&ClsId::from_class_name(section.get("class")?)?);

        (class != AlifeClass::Unknown).then(|| (name, class, entities.get(&EntityName::of_section(name))))
      })
      .collect();

    let mut check = |kind: &str,
                     effect: &str,
                     is_kind: fn(&AlifeClass) -> bool,
                     is_defined: fn(Option<&EntityDefinition>) -> bool| {
      let of_kind = || sections.iter().filter(|(_, class, _)| is_kind(class));
      let undefined: Vec<&str> = of_kind()
        .filter(|(_, _, entity)| !is_defined(*entity))
        .map(|(name, ..)| *name)
        .collect();

      if let Some(first) = undefined.first() {
        issues.push(ConfigIssue {
          file: String::from(system.get_path()),
          section: Some(String::from(*first)),
          key: None,
          message: format!(
            "has no {kind} definition, as {} of the {} {kind} sections have none, so {effect}",
            undefined.len(),
            of_kind().count()
          ),
          severity: Severity::Warning,
        });
      }
    };

    check(
      "entity",
      "their objects do nothing",
      |_| true,
      |entity| entity.is_some(),
    );

    // A section without an entity is told of once, by the check above.
    check(
      "item",
      "nobody takes or uses them",
      AlifeClass::is_inventory_item,
      |entity| entity.is_none_or(|entity| entity.item.is_some()),
    );
    check(
      "creature",
      "they neither move, attack nor take harm",
      |class| CreatureTypeImport::read(class).is_some() || *class == AlifeClass::CseAlifeTrader,
      |entity| entity.is_none_or(|entity| entity.creature.is_some()),
    );
  }
}
