use xrf_game_attributes::{AttributeRegistry, CreatureAttributes};
use xrf_game_contract::{ProjectileLaunch, Shot, ViewState};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{RandomStreams, RowMut};

use crate::attribute::weapon_modifiers::WeaponModifiers;
use crate::event::weapon_event::WeaponEvent;
use crate::inventory::holder_inventory::HolderInventory;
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
  /// View that the recoil turns. `None` for a holder without its own view, which has no recoil.
  pub(crate) view: Option<RowMut<'a, ViewState>>,
  pub(crate) events: &'a mut Vec<WeaponEvent>,
  pub(crate) shots: &'a mut Vec<Shot>,
  pub(crate) launches: &'a mut Vec<ProjectileLaunch>,
}

impl HolderContext<'_> {
  /// Returns what modifies `weapon` in the holder's hands now.
  pub(crate) fn get_modifiers(&self, weapon: ObjectId) -> WeaponModifiers<'_> {
    WeaponModifiers {
      registry: self.attributes,
      objects: self.objects,
      worn: self.inventory,
      weapon,
      holder: self.holder,
      holder_row: self.attribute_row,
    }
  }
}
