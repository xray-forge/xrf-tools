use xrf_collections::BTreeSet;

use crate::id::id_map::IdMap;
use crate::id::object_id::ObjectId;
use crate::record::object_ammo::ObjectAmmo;
use crate::record::object_box::ObjectBox;
use crate::record::object_character::ObjectCharacter;
use crate::record::object_creature::ObjectCreature;
use crate::record::object_item::ObjectItem;
use crate::record::object_magazine::ObjectMagazine;
use crate::record::object_record::ObjectRecord;
use crate::record::object_schedule::ObjectSchedule;
use crate::record::object_switching::ObjectSwitching;
use crate::record::object_trader::ObjectTrader;
use crate::record::object_visual::ObjectVisual;
use crate::record::object_weapon::ObjectWeapon;
use crate::registry::object_registry::ObjectRegistry;

impl ObjectRegistry {
  /// Returns the schedule table: stalkers, monsters, smart terrains and squads A-Life may update offline.
  pub fn get_schedules(&self) -> &IdMap<ObjectSchedule> {
    &self.schedules
  }

  /// Returns the schedule table mutably, to change row values.
  pub fn get_schedules_mut(&mut self) -> &mut IdMap<ObjectSchedule> {
    &mut self.schedules
  }

  /// Sets `id`'s schedule row; `false` when it does not exist.
  pub fn set_schedule(&mut self, id: ObjectId, schedule: ObjectSchedule) -> bool {
    Self::set_row(&self.records, &mut self.schedules, id, schedule)
  }

  /// Sets how `id` switches online and offline; `false` when it does not exist.
  pub fn set_switching(&mut self, id: ObjectId, switching: ObjectSwitching) -> bool {
    let Some(record) = self.records.get_mut(id) else {
      return false;
    };

    record.switching = switching;

    true
  }

  /// Returns the creatures table: stalkers, monsters and the actor.
  pub fn get_creatures(&self) -> &IdMap<ObjectCreature> {
    &self.creatures
  }

  /// Returns whether `id` is a living creature; `false` also for an object without a creature row.
  pub fn is_alive(&self, id: ObjectId) -> bool {
    self.creatures.get(id).is_some_and(ObjectCreature::is_alive)
  }

  /// Sets `id`'s creature row; `false` when it does not exist. The lifecycle tells when the
  /// creature dies or comes to life.
  pub fn set_creature(&mut self, id: ObjectId, creature: ObjectCreature) -> bool {
    if !self.records.contains(id) {
      return false;
    }

    if creature.is_alive() != self.is_alive(id) {
      self.lifecycle.add_life_change(id);
    }

    self.creatures.insert(id, creature);

    true
  }

  /// Returns the ammo box table.
  pub fn get_ammo(&self) -> &IdMap<ObjectAmmo> {
    &self.ammo
  }

  /// Sets `id`'s ammo row; `false` when it does not exist.
  pub fn set_ammo(&mut self, id: ObjectId, ammo: ObjectAmmo) -> bool {
    Self::set_row(&self.records, &mut self.ammo, id, ammo)
  }

  /// Returns the inventory items table.
  pub fn get_items(&self) -> &IdMap<ObjectItem> {
    &self.items
  }

  /// Sets `id`'s item row; `false` when it does not exist.
  pub fn set_item(&mut self, id: ObjectId, item: ObjectItem) -> bool {
    Self::set_row(&self.records, &mut self.items, id, item)
  }

  /// Returns the inventory boxes table.
  pub fn get_boxes(&self) -> &IdMap<ObjectBox> {
    &self.boxes
  }

  /// Sets `id`'s box row; `false` when it does not exist.
  pub fn set_box(&mut self, id: ObjectId, row: ObjectBox) -> bool {
    Self::set_row(&self.records, &mut self.boxes, id, row)
  }

  /// Returns the weapons table.
  pub fn get_weapons(&self) -> &IdMap<ObjectWeapon> {
    &self.weapons
  }

  /// Sets `id`'s weapon row; `false` when it does not exist.
  pub fn set_weapon(&mut self, id: ObjectId, weapon: ObjectWeapon) -> bool {
    Self::set_row(&self.records, &mut self.weapons, id, weapon)
  }

  /// Returns the table of the second attacks built into weapons.
  pub fn get_secondary_weapons(&self) -> &IdMap<ObjectWeapon> {
    &self.secondary_weapons
  }

  /// Returns what is in `magazine`, or `None` for one that nothing was ever loaded in.
  pub fn get_magazine(&self, magazine: ObjectMagazine) -> Option<&ObjectWeapon> {
    let ObjectMagazine { item, is_secondary } = magazine;

    if is_secondary {
      self.secondary_weapons.get(item)
    } else {
      self.weapons.get(item)
    }
  }

  /// Sets what is in `magazine`; `false` when its item does not exist.
  pub fn set_magazine(&mut self, magazine: ObjectMagazine, row: ObjectWeapon) -> bool {
    let ObjectMagazine { item, is_secondary } = magazine;

    if !is_secondary {
      return self.set_weapon(item, row);
    }

    Self::set_row(&self.records, &mut self.secondary_weapons, item, row)
  }

  /// Returns the traders table: stalkers, traders and the actor.
  pub fn get_traders(&self) -> &IdMap<ObjectTrader> {
    &self.traders
  }

  /// Sets `id`'s trader row; `false` when it does not exist.
  ///
  /// Its character is not marked used, since X-Ray counts only picks.
  pub fn set_trader(&mut self, id: ObjectId, trader: ObjectTrader) -> bool {
    Self::set_row(&self.records, &mut self.traders, id, trader)
  }

  /// Assigns `character` to trader `id` with its rank, reputation and visual (`set_specific_character`); `false`
  /// without a trader row.
  ///
  /// The character is marked used, and the previous one is freed.
  pub fn assign_character(&mut self, id: ObjectId, character: ObjectCharacter) -> bool {
    let Some(trader) = self.traders.get_mut(id) else {
      return false;
    };

    if let Some(previous) = trader.character.take() {
      self.used_characters.remove(&previous);
    }

    self.used_characters.insert(character.id.clone());
    trader.character = Some(character.id);
    trader.rank = character.rank;
    trader.reputation = character.reputation;

    if let Some(visual) = character.visual {
      self.visuals.insert(id, visual);
    }

    true
  }

  /// Returns the visuals table (`CSE_Visual`).
  pub fn get_visuals(&self) -> &IdMap<ObjectVisual> {
    &self.visuals
  }

  /// Sets `id`'s visual (`CSE_Visual::set_visual`); `false` when it does not exist.
  pub fn set_visual(&mut self, id: ObjectId, visual: ObjectVisual) -> bool {
    Self::set_row(&self.records, &mut self.visuals, id, visual)
  }

  /// Returns the characters handed out by picks, in id order.
  pub fn get_used_characters(&self) -> &BTreeSet<String> {
    &self.used_characters
  }

  /// Sets the row of `id` in `table`; `false` when `records` has no such object.
  fn set_row<T>(records: &IdMap<ObjectRecord>, table: &mut IdMap<T>, id: ObjectId, row: T) -> bool {
    if !records.contains(id) {
      return false;
    }

    table.insert(id, row);

    true
  }
}
