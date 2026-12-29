use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};

use crate::inventory::inventory_mut::InventoryMut;
use crate::supply::supply_list::SupplyList;
use crate::supply::supply_loadout::SupplyLoadout;
use crate::supply::supply_roll::SupplyRoll;

impl InventoryMut<'_> {
  /// Gives `owner` the supplies of `list`, as X-Ray's `CSE_ALifeObject::spawn_supplies`, and returns how many items it
  /// made.
  ///
  /// Each loadout section gives one line, drawn from those offered on the level of the roll, and a weapon comes with
  /// boxes of the line's ammo type. Then each `[spawn]` line gives its count, each item by its chance. An entity that
  /// makes no inventory item is logged and skipped.
  pub fn supply(
    &mut self,
    registry: &mut ObjectRegistry,
    owner: ObjectId,
    list: &SupplyList,
    roll: &mut SupplyRoll<'_>,
  ) -> usize {
    let mut entities: Vec<EntityName> = Vec::new();

    for loadout in &list.loadouts {
      let offered: Vec<&SupplyLoadout> = loadout.iter().filter(|line| line.is_offered_on(roll.level)).collect();
      let picked: usize = usize::try_from(roll.random.below(offered.len() as u64)).unwrap_or_default();
      let Some(line) = offered.get(picked) else {
        continue;
      };

      entities.push(line.entity.clone());

      let ammo_classes: &[EntityName] = self.items.get_ammo_classes(&line.entity);

      // A line that names a type past the last gets the last one, as X-Ray's search ends there.
      if let Some(ammo) = ammo_classes.get(line.ammo_type).or_else(|| ammo_classes.last()) {
        entities.extend((0..line.boxes).map(|_| ammo.clone()));
      }
    }

    for item in &list.items {
      for _ in 0..item.count {
        if roll.random.chance(item.probability) {
          entities.push(item.entity.clone());
        }
      }
    }

    let mut made: usize = 0;

    for entity in &entities {
      match self.give(registry, owner, entity) {
        Ok(_) => made += 1,
        Err(refusal) => log::debug!("Supply '{entity}' left out of {owner}'s inventory: {refusal}"),
      }
    }

    made
  }
}
