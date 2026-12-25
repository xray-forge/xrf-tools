use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory_mut::InventoryMut;
use crate::supply::supply_list::SupplyList;
use crate::supply::supply_loadout::SupplyLoadout;
use crate::supply::supply_roll::SupplyRoll;

impl InventoryMut<'_> {
  /// Gives `owner` what `list` supplies, as `CSE_ALifeObject::spawn_supplies` makes it: one line picked from each
  /// loadout section among those offered on the roll's level, a weapon with its boxes of the ammo type the line names,
  /// then each `[spawn]` line's count, each item by its chance. Sections that make no inventory item are logged and
  /// skipped, as the engine skips a missing section. Answers how many items it made.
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

      // Its last type where the line names one past it, as the engine's search ends on the last.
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
