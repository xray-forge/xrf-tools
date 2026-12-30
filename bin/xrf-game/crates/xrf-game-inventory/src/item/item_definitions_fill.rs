use xrf_game_objects::{EntityName, ObjectAmmo, ObjectId, ObjectItem, ObjectPlace, ObjectRegistry, ObjectVisual};

use crate::item::item_definition::ItemDefinition;
use crate::item::item_definitions::ItemDefinitions;
use crate::item::item_part::ItemPart;

impl ItemDefinitions {
  /// Fills the rows of `item`, just created, and returns whether it is an inventory item.
  ///
  /// The item gets full condition (`CSE_ALifeInventoryItem`) and the visual of its definition (`CSE_ALifeItem`). An
  /// ammo box is full (`CSE_ALifeItemAmmo`), and a weapon has an empty magazine (`CSE_ALifeItemWeapon`).
  pub fn fill_made(&self, registry: &mut ObjectRegistry, item: ObjectId) -> bool {
    self.fill_placed(registry, item, &ItemPart::default())
  }

  /// Fills the rows of `item`, which a new game places, and returns whether it is an inventory item.
  ///
  /// The definition decides which rows the item has. `part` gives their values, and those of a new item
  /// ([`Self::fill_made`]) stand where it tells none. What the part has fitted to the item is created in it, and gets
  /// its place as the item comes online ([`InventoryMut::place_online`](crate::InventoryMut::place_online)).
  pub fn fill_placed(&self, registry: &mut ObjectRegistry, item: ObjectId, part: &ItemPart) -> bool {
    let Some(definition): Option<&ItemDefinition> = registry
      .get_records()
      .get(item)
      .and_then(|record| self.get(&record.entity))
    else {
      return false;
    };

    registry.set_item(
      item,
      ObjectItem {
        condition: part.condition.unwrap_or(ObjectItem::NEW_CONDITION),
      },
    );

    if let Some(visual) = definition.visual.as_deref().and_then(ObjectVisual::of_name) {
      registry.set_visual(item, visual);
    }

    if let Some(box_size) = definition.box_size {
      registry.set_ammo(
        item,
        ObjectAmmo {
          rounds: part.rounds.unwrap_or(box_size),
        },
      );
    }

    if definition.r#type.has_weapon_state() {
      registry.set_weapon(item, part.create_weapon());
    }

    for entity in &part.fitted {
      self.create_inside(registry, item, &EntityName::new(entity.get_name()));
    }

    true
  }

  /// Creates a new item of `entity` in `holder`, before the game began.
  fn create_inside(&self, registry: &mut ObjectRegistry, holder: ObjectId, entity: &EntityName) {
    let place: Option<ObjectPlace> = registry.get_place(holder);

    if let Some(created) = place.and_then(|place| registry.create_in_play(entity, place)) {
      self.fill_made(registry, created);
      registry.transfer(created, Some(holder), 0);
    }
  }
}
