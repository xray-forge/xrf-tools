use xrf_game_attributes::{AttributeRegistry, CreatureAttributes};
use xrf_game_contract::{ProjectileLaunch, Shot, Strike, ViewState};
use xrf_game_objects::{ObjectId, ObjectItem, ObjectRegistry};
use xrf_game_world::{RandomStreams, RowMut};

use crate::attribute::weapon_modifiers::WeaponModifiers;
use crate::event::weapon_event::WeaponEvent;
use crate::inventory::holder_inventory::HolderInventory;
use crate::state::weapon_attack::WeaponAttack;
use crate::state::weapon_hand::WeaponHand;
use crate::system::weapon_shooter::WeaponShooter;

/// Data that a step of one holder reads and writes besides the holder's own state.
pub(crate) struct HolderContext<'a> {
  pub(crate) attributes: &'a AttributeRegistry,
  /// Attribute row of the holder; `None` for one without timed effects.
  pub(crate) attribute_row: Option<&'a CreatureAttributes>,
  pub(crate) objects: &'a mut ObjectRegistry,
  pub(crate) random: &'a mut RandomStreams,
  pub(crate) inventory: &'a mut dyn HolderInventory,
  pub(crate) holder: ObjectId,
  pub(crate) shooter: WeaponShooter,
  /// View that the recoil turns. `None` for a holder without its own view, which has no recoil and no crosshair.
  pub(crate) view: Option<RowMut<'a, ViewState>>,
  pub(crate) events: &'a mut Vec<WeaponEvent>,
  pub(crate) shots: &'a mut Vec<Shot>,
  pub(crate) launches: &'a mut Vec<ProjectileLaunch>,
  pub(crate) strikes: &'a mut Vec<Strike>,
}

impl HolderContext<'_> {
  /// Lists the attachments that act on the attack of the weapon in `hand`.
  pub(crate) fn list_acting(&self, hand: &WeaponHand) -> Vec<ObjectId> {
    hand
      .get_fitted_item()
      .map(|item| self.inventory.list_fitted(self.objects, item))
      .unwrap_or_default()
  }

  /// Returns the condition of the item that the attack of the weapon in `hand` wears.
  pub(crate) fn get_condition(&self, hand: &WeaponHand) -> f32 {
    self
      .objects
      .get_items()
      .get(hand.get_source())
      .map_or(ObjectItem::NEW_CONDITION, |item| item.condition)
  }

  /// Returns what modifies the attack of the weapon in `hand` now.
  pub(crate) fn get_modifiers(&self, hand: &WeaponHand) -> WeaponModifiers<'_> {
    self.get_attack_modifiers(hand, hand.attack)
  }

  /// Returns what modifies `attack` of the weapon in `hand` now, whichever attack it is in.
  pub(crate) fn get_attack_modifiers(&self, hand: &WeaponHand, attack: WeaponAttack) -> WeaponModifiers<'_> {
    WeaponModifiers {
      registry: self.attributes,
      objects: self.objects,
      worn: self.inventory,
      fitted_item: attack.get_fitted_item(hand.item),
      holder: self.holder,
      holder_row: self.attribute_row,
    }
  }
}
