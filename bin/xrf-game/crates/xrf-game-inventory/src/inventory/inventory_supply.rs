use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::item::item_config::ItemConfig;
use crate::supply::supply_list::SupplyList;
use crate::supply::supply_loadout::SupplyLoadout;
use crate::supply::supply_roll::SupplyRoll;

impl Inventory {
  /// Gives `owner` what `list` supplies, as `CSE_ALifeObject::spawn_supplies` makes it: one line picked from each
  /// loadout section among those offered on the roll's level, a weapon with its boxes of the ammo type the line names,
  /// then each `[spawn]` line's count, each item by its chance. Sections that make no inventory item are logged and
  /// skipped, as the engine skips a missing section. Answers how many items it made.
  pub fn supply(
    &mut self,
    registry: &mut ObjectRegistry,
    (owner, list): (ObjectId, &SupplyList),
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

      if let Some(ammo) = self
        .get_items()
        .get(&line.section)
        .and_then(|config| Self::find_ammo(config, line.ammo_type))
      {
        sections.extend((0..line.boxes).map(|_| ammo.to_owned()));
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
      match self.give(registry, (owner, section), roll.tick) {
        Ok(_) => made += 1,
        Err(refusal) => log::debug!("Supply '{section}' left out of {owner}'s inventory: {refusal}"),
      }
    }

    made
  }

  /// Returns the ammo a weapon's loadout line makes: its `ammo_type`th ammo class, or the last when it has fewer, as the
  /// engine's search ends on the last; `None` for an item firing nothing.
  fn find_ammo(config: &ItemConfig, ammo_type: usize) -> Option<&str> {
    config
      .ammo_classes
      .get(ammo_type)
      .or_else(|| config.ammo_classes.last())
      .map(String::as_str)
  }
}
