use xrf_game_objects::{ObjectAmmo, ObjectId, ObjectItem, ObjectRegistry, ObjectVisual, ObjectWeapon};

use crate::item::item_definition::ItemDefinition;
use crate::item::item_definitions::ItemDefinitions;

impl ItemDefinitions {
  /// Gives `item`, just made of an item section, the rows its server class's constructor gives a new one, as every item
  /// made in play is filled: new (`CSE_ALifeInventoryItem`), in its definition's visual (`CSE_ALifeItem`), an ammo box
  /// full (`CSE_ALifeItemAmmo`), and a weapon with an empty magazine and no addons (`CSE_ALifeItemWeapon`, whose
  /// constructor loads and attaches nothing). `false` for an object whose section makes no inventory item,
  /// left as it was.
  pub fn fill_made(&self, registry: &mut ObjectRegistry, item: ObjectId) -> bool {
    let Some(definition): Option<&ItemDefinition> = registry
      .get_records()
      .get(item)
      .and_then(|record| self.get(&record.section))
    else {
      return false;
    };

    registry.set_item(
      item,
      ObjectItem {
        condition: ObjectItem::NEW_CONDITION,
      },
    );

    if let Some(visual) = definition.visual.as_deref().and_then(ObjectVisual::of_name) {
      registry.set_visual(item, visual);
    }

    if let Some(rounds) = definition.box_size {
      registry.set_ammo(item, ObjectAmmo { rounds });
    }

    if definition.class.get_alife_class().is_weapon() {
      registry.set_weapon(
        item,
        ObjectWeapon {
          rounds: 0,
          ammo_type: 0,
          addon_flags: 0,
        },
      );
    }

    true
  }
}
