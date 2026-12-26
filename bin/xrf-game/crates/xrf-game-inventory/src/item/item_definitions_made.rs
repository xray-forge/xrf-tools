use xrf_game_objects::{ObjectAmmo, ObjectId, ObjectItem, ObjectRegistry, ObjectVisual, ObjectWeapon};

use crate::item::item_definition::ItemDefinition;
use crate::item::item_definitions::ItemDefinitions;

impl ItemDefinitions {
  /// Fills the rows of `item`, just created from an item section, and returns whether it is an inventory item.
  ///
  /// The item gets full condition (`CSE_ALifeInventoryItem`) and the visual of its definition (`CSE_ALifeItem`). An
  /// ammo box is full (`CSE_ALifeItemAmmo`), and a weapon has an empty magazine and no addons (`CSE_ALifeItemWeapon`).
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
