use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory_error::InventoryError;
use crate::inventory::inventory_mut::InventoryMut;
use crate::money::money_store::MoneyStore;

impl InventoryMut<'_> {
  /// Gives `amount` of money to `owner`, who never has more than [`MoneyStore::MAX`].
  ///
  /// # Errors
  ///
  /// Refuses an owner without an inventory.
  pub fn give_money(&mut self, registry: &ObjectRegistry, owner: ObjectId, amount: u32) -> Result<(), InventoryError> {
    self.get().require_inventory(registry, owner)?;

    let held: u32 = self.stores.money.get(owner);

    self
      .stores
      .money
      .set(owner, held.saturating_add(amount).min(MoneyStore::MAX), self.tick);

    Ok(())
  }

  /// Takes `amount` of money from `owner`.
  ///
  /// # Errors
  ///
  /// Refuses an owner without an inventory, and one with less, who keeps it all.
  pub fn take_money(&mut self, registry: &ObjectRegistry, owner: ObjectId, amount: u32) -> Result<(), InventoryError> {
    self.get().require_inventory(registry, owner)?;

    let held: u32 = self.stores.money.get(owner);
    let left: u32 = held
      .checked_sub(amount)
      .ok_or(InventoryError::NotEnoughMoney { held, amount })?;

    self.stores.money.set(owner, left, self.tick);

    Ok(())
  }
}
