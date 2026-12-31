use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRegistry, TeleportCause};
use xrf_math::glam::Vec3;

use crate::hooks::inventory_drop::InventoryDrop;
use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_mut::InventoryMut;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::scene::inventory_scene::InventoryScene;
use crate::scene::inventory_scene_mut::InventorySceneMut;

impl InventoryMut<'_> {
  /// Distance ahead of an owner's eye at which it lets go of an item, in metres.
  pub const DROP_AHEAD: f32 = 0.5;

  /// Depth below an owner's eye at which it lets go of an item, in metres: about the height of a hand.
  const DROP_BELOW_EYE: f32 = 0.35;

  /// Least height above its feet at which an owner lets go of an item, in metres, as when it crawls.
  const LEAST_DROP_HEIGHT: f32 = 0.2;

  /// Height above its feet from which an owner without an eye drops an item, in metres.
  const DROP_HEIGHT: f32 = 1.0;

  /// Drops `item`, which `owner` carries, at `place`, out of its inventory place and the hand (`CInventory::DropItem`).
  /// No guard runs, and the rules for an owner's own command are those of [`Self::apply`].
  ///
  /// # Errors
  ///
  /// Refuses an item `owner` does not carry.
  pub fn drop_item(
    &mut self,
    registry: &mut ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
    place: ObjectPlace,
  ) -> Result<(), InventoryRefusal> {
    if !registry.is_carrying(owner, item) {
      return Err(InventoryRefusal::NotHeld);
    }

    self.leave_place(registry, item);
    registry.transfer(item, None, self.tick);
    registry.teleport_to(item, place, TeleportCause::Drop);

    Ok(())
  }

  /// Drops `item` at the place of [`Self::find_drop_place`] by the owner's command. `is_from_hand` marks a command that
  /// names only the hand.
  ///
  /// The `inventory.drop` guard gets the decision of the game's rule once, and its own result replaces it.
  ///
  /// # Errors
  ///
  /// Refuses an item `owner` does not carry, and a drop that the guard refuses.
  pub(crate) fn drop_ahead(
    &mut self,
    scene: InventorySceneMut<'_>,
    owner: ObjectId,
    item: ObjectId,
    is_from_hand: bool,
  ) -> Result<(), InventoryRefusal> {
    if !scene.registry.is_carrying(owner, item) {
      return Err(InventoryRefusal::NotHeld);
    }

    let place: ObjectPlace = Self::find_drop_place(scene.get(), owner)?;
    let refusal: Option<InventoryRefusal> = self.find_drop_refusal(scene.registry, owner, item, is_from_hand);
    let drop: InventoryDrop = InventoryDrop {
      owner,
      item,
      is_allowed: refusal.is_none(),
    };

    if !(scene.hooks.before_drop.get())(scene.registry, drop) {
      return Err(refusal.unwrap_or(InventoryRefusal::DropRefused));
    }

    self.drop_item(scene.registry, owner, item, place)
  }

  /// Returns the reason why the game's rule refuses a drop by command, or `None` for an allowed one
  /// (`CActor::g_PerformDrop`, the actor menu). It refuses quest items and what carries one, and the item in hand from
  /// a slot that keeps it.
  fn find_drop_refusal(
    &self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    item: ObjectId,
    is_from_hand: bool,
  ) -> Option<InventoryRefusal> {
    let read: Inventory<'_> = self.get();

    if read.is_kept(registry, item) {
      return Some(InventoryRefusal::QuestItem);
    }

    let is_kept_there: bool = read.find_active(owner).is_some_and(|slot| slot.is_kept_on_drop);

    (is_from_hand && is_kept_there).then_some(InventoryRefusal::KeptOnDrop)
  }

  /// Returns the place where `owner` lets go of an item, from which the item falls.
  ///
  /// It is a point [`Self::DROP_AHEAD`] ahead of the eye, measured level, at the height of the hand. An owner without
  /// an eye or facing a wall drops from right over its feet, so the item never starts behind the wall.
  ///
  /// The item takes the owner's level and graph vertex.
  fn find_drop_place(scene: InventoryScene<'_>, owner: ObjectId) -> Result<ObjectPlace, InventoryRefusal> {
    let InventoryScene { registry, world, .. } = scene;
    let standing: ObjectPlace = registry.get_place(owner).ok_or(InventoryRefusal::NoOwner)?;
    let position: Vec3 = match world.get_eye(owner) {
      Some((eye, forward)) => {
        let height: f32 = (eye.y - Self::DROP_BELOW_EYE).max(standing.position.y + Self::LEAST_DROP_HEIGHT);
        let over: Vec3 = standing.position.with_y(height);
        let ahead: Vec3 = over + forward.with_y(0.0).normalize_or_zero() * Self::DROP_AHEAD;

        if world.is_way_clear(over, ahead) { ahead } else { over }
      }
      None => standing.position + Vec3::Y * Self::DROP_HEIGHT,
    };

    Ok(ObjectPlace { position, ..standing })
  }
}
