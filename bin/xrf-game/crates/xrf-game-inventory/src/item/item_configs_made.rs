use xrf_game_objects::{ObjectAmmo, ObjectId, ObjectItem, ObjectRegistry, ObjectWeapon};
use xrf_spawn::AlifeClass;

use crate::item::item_config::ItemConfig;
use crate::item::item_configs::ItemConfigs;

impl ItemConfigs {
  /// Gives `item`, just made of an item section, the rows its server class's constructor gives a new one, as every item
  /// made in play is filled: new (`CSE_ALifeInventoryItem`), in its section's visual (`CSE_ALifeItem`), an ammo box
  /// full (`CSE_ALifeItemAmmo`), and a weapon with an empty magazine and no addons (`CSE_ALifeItemWeapon`, whose
  /// constructor loads and attaches nothing). `false` for an object whose section makes no inventory item,
  /// left as it was.
  pub fn fill_made(&self, registry: &mut ObjectRegistry, item: ObjectId) -> bool {
    let Some((class, config)): Option<(AlifeClass, &ItemConfig)> =
      registry.get_records().get(item).and_then(|record| {
        Some((
          AlifeClass::from_cls_id(self.get_class(&record.section)?),
          self.get(&record.section)?,
        ))
      })
    else {
      return false;
    };

    registry.set_item(
      item,
      ObjectItem {
        condition: ObjectItem::NEW_CONDITION,
      },
    );

    if let Some(visual) = &config.visual {
      registry.set_visual(item, visual.clone());
    }

    if let Some(rounds) = config.box_size {
      registry.set_ammo(item, ObjectAmmo { rounds });
    }

    if class.is_weapon() {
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
