use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory_mut::InventoryMut;
use crate::supply::supply_list::SupplyList;
use crate::supply::supply_loadout::SupplyLoadout;
use crate::supply::supply_roll::SupplyRoll;

impl InventoryMut<'_> {
  /// Gives `owner` the supplies of `list`, as X-Ray's `CSE_ALifeObject::spawn_supplies`, and returns how many items it
  /// made.
  ///
  /// Each loadout section gives one line, drawn from those offered on the level of the roll, and a weapon comes with
  /// boxes of the line's ammo type. Then each `[spawn]` line gives its count, each item by its chance. A section that
  /// makes no inventory item is logged and skipped.
  pub fn supply(
    &mut self,
    registry: &mut ObjectRegistry,
    owner: ObjectId,
    list: &SupplyList,
    roll: &mut SupplyRoll<'_>,
  ) -> usize {
    let mut sections: Vec<String> = Vec::new();

    for loadout in &list.loadouts {
      let offered: Vec<&SupplyLoadout> = loadout.iter().filter(|line| line.is_offered_on(roll.level)).collect();
      let picked: usize = usize::try_from(roll.random.below(offered.len() as u64)).unwrap_or_default();
      let Some(line) = offered.get(picked) else {
        continue;
      };

      sections.push(line.section.clone());

      let ammo_classes: &[String] = self.items.get_ammo_classes(&line.section);

      // A line that names a type past the last gets the last one, as X-Ray's search ends there.
      if let Some(ammo) = ammo_classes.get(line.ammo_type).or_else(|| ammo_classes.last()) {
        sections.extend((0..line.boxes).map(|_| ammo.clone()));
      }
    }

    for item in &list.items {
      for _ in 0..item.count {
        if roll.random.chance(item.probability) {
          sections.push(item.section.clone());
        }
      }
    }

    let mut made: usize = 0;

    for section in &sections {
      match self.give(registry, owner, section) {
        Ok(_) => made += 1,
        Err(refusal) => log::debug!("Supply '{section}' left out of {owner}'s inventory: {refusal}"),
      }
    }

    made
  }
}
